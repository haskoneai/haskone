//! The Localhost page's live figures: a strip of tiles at the top (servers
//! running, the stack's CPU and memory with their curves, how long it has
//! been up) and each server card's own CPU, memory, curve and up time.
//! Each server's figures add up its process and the processes it started
//! (Apache runs a child that serves the requests), read from the app's own
//! process snapshot by the PID the supervisor reports: nothing more is
//! sampled. The curves start when the page opens and keep the last
//! `POINTS` samples.

use std::collections::{HashMap, VecDeque};

use super::stack_pool::{Unit, units};
use super::*;
use crate::commands::{DevServer, DevStackView};
use crate::frontend::charts;
use crate::frontend::layout::anchor_probe;

/// Samples kept for a curve: a minute at the usual rate.
const POINTS: usize = 60;
/// The tile curves' and server curves' height.
pub(super) const CURVE_HEIGHT: f32 = 26.;

/// One process as the figures need it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Proc {
    pub pid: u32,
    pub ppid: u32,
    /// Percent of the whole machine.
    pub cpu: f64,
    /// Private memory, bytes.
    pub memory: u64,
    /// When it started, milliseconds since 1970.
    pub born: i64,
}

/// A server's figures: its process and every process it started.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::frontend) struct Load {
    pub cpu: f64,
    pub memory: u64,
    /// When the server's own process started.
    pub born: Option<i64>,
}

/// The figures of `pid` and its descendants. A child must have started
/// after its parent: a reused parent PID does not adopt older processes.
pub(super) fn load_of(procs: &[Proc], pid: u32) -> Option<Load> {
    let root = procs.iter().find(|p| p.pid == pid)?;
    let mut load = Load {
        cpu: root.cpu,
        memory: root.memory,
        born: Some(root.born),
    };
    let mut family = vec![(root.pid, root.born)];
    let mut at = 0;
    while at < family.len() {
        let (parent, born) = family[at];
        for child in procs
            .iter()
            .filter(|p| p.ppid == parent && p.pid != parent && p.born >= born)
        {
            if family.iter().all(|&(pid, _)| pid != child.pid) {
                load.cpu += child.cpu;
                load.memory += child.memory;
                family.push((child.pid, child.born));
            }
        }
        at += 1;
    }
    Some(load)
}

/// The figures of several processes together (a PHP pool), each with
/// its descendants; up since the earliest. None when none of them runs.
pub(super) fn load_of_all(procs: &[Proc], pids: &[u32]) -> Option<Load> {
    pids.iter()
        .filter_map(|&pid| load_of(procs, pid))
        .reduce(|a, b| Load {
            cpu: a.cpu + b.cpu,
            memory: a.memory + b.memory,
            born: match (a.born, b.born) {
                (Some(x), Some(y)) => Some(x.min(y)),
                (x, y) => x.or(y),
            },
        })
}

/// A curve's samples, oldest first; none where nothing ran.
#[derive(Clone, Debug, Default)]
pub(in crate::frontend) struct Curve(VecDeque<Option<f64>>);

impl Curve {
    pub(super) fn push(&mut self, value: Option<f64>) {
        if self.0.len() == POINTS {
            self.0.pop_front();
        }
        self.0.push_back(value);
    }

    pub(super) fn samples(&self) -> Vec<Option<f64>> {
        self.0.iter().copied().collect()
    }

    /// The highest sample, for the tiles' "Peak".
    pub(super) fn peak(&self) -> Option<f64> {
        self.0.iter().flatten().copied().reduce(f64::max)
    }

    /// The curve filling its box, against `least` or its own peak when
    /// that is higher, so a quiet one and a busy one both show their shape.
    pub(super) fn draw(&self, least: f64, color: Hsla) -> AnyElement {
        curve(self.samples(), self.peak().unwrap_or(0.).max(least), color)
    }
}

/// The figures and curves, by server name, and the stack's totals.
#[derive(Clone, Debug, Default)]
pub(in crate::frontend) struct StackLoad {
    loads: HashMap<String, Load>,
    cpu: HashMap<String, Curve>,
    total_cpu: Curve,
    total_memory: Curve,
    total: Option<Load>,
    /// The snapshot the curves last took a point from.
    seq: Option<u64>,
}

impl StackLoad {
    /// Takes one sample of every card in `units` from `procs`, the
    /// processes of snapshot `seq`. The same snapshot again (the server
    /// list changed in between) updates the figures but adds no point.
    fn sample(&mut self, units: &[Unit], procs: &[Proc], seq: u64) {
        let fresh = self.seq != Some(seq);
        self.seq = Some(seq);
        let mut total: Option<Load> = None;
        let mut seen = Vec::new();
        for unit in units {
            let server = &unit.server;
            let load = load_of_all(procs, &unit.pids);
            let curve = self.cpu.entry(server.name.clone()).or_default();
            if fresh {
                curve.push(load.map(|l| l.cpu));
            }
            match load {
                Some(load) => {
                    self.loads.insert(server.name.clone(), load);
                    let sum = total.get_or_insert_with(Load::default);
                    sum.cpu += load.cpu;
                    sum.memory += load.memory;
                    sum.born = match (sum.born, load.born) {
                        (Some(a), Some(b)) => Some(a.min(b)),
                        (a, b) => a.or(b),
                    };
                }
                None => {
                    self.loads.remove(&server.name);
                }
            }
            seen.push(server.name.as_str());
        }
        // Servers no longer listed (Nginx turned off) leave their curves.
        self.cpu.retain(|name, _| seen.contains(&name.as_str()));
        self.loads.retain(|name, _| seen.contains(&name.as_str()));
        if fresh {
            self.total_cpu.push(total.map(|t| t.cpu));
            self.total_memory.push(total.map(|t| t.memory as f64));
        }
        self.total = total;
    }
}

/// Milliseconds since 1970, now.
pub(super) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// A curve drawn as a cached image (`charts::sparkline_image`), filling
/// its box; `top` is the value at the top edge.
fn curve(samples: Vec<Option<f64>>, top: f64, color: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let scale = window.scale_factor();
            let size = (
                (f32::from(bounds.size.width) * scale).round() as u32,
                (f32::from(bounds.size.height) * scale).round() as u32,
            );
            // Nothing ran yet: no line along the bottom.
            let readings = samples.iter().flatten().count();
            if size.0 == 0 || size.1 == 0 || samples.len() < 2 || readings == 0 {
                return;
            }
            if let Some(image) =
                charts::sparkline_image(&samples, top.max(f64::EPSILON), size, scale, color, window)
            {
                let _ = window.paint_image(bounds, bounds, Corners::default(), image, 0, false);
            }
        },
    )
    .size_full()
    .into_any_element()
}

pub(super) fn percent(value: f64) -> String {
    crate::regional::number!("{:.1}%", value)
}

impl Desktop {
    /// With each snapshot, and when the server list arrives, while the
    /// Localhost page shows: the servers' figures from the snapshot.
    pub(in crate::frontend) fn stack_sample(&mut self) {
        if self.nav.page != Page::Stack {
            return;
        }
        let Some(view) = self.held.dev_stack.get() else {
            return;
        };
        let Some(snapshot) = self.snapshot.as_ref() else {
            return;
        };
        let procs: Vec<Proc> = snapshot
            .processes
            .iter()
            .map(|p| Proc {
                pid: p.pid,
                ppid: p.ppid,
                cpu: f64::from(p.cpu),
                memory: p.private_ws,
                born: p.create_time.0,
            })
            .collect();
        let (units, seq) = (units(&view.servers), snapshot.seq);
        self.nav.stack_load.sample(&units, &procs, seq);
    }

    /// A server's own figures, while it runs: its load as last sampled.
    pub(super) fn stack_server_load(&self, server: &DevServer) -> Option<Load> {
        self.nav.stack_load.loads.get(&server.name).copied()
    }

    /// A server's CPU over the last minute.
    pub(super) fn stack_server_curve(&self, server: &DevServer) -> Option<&Curve> {
        self.nav.stack_load.cpu.get(&server.name)
    }

    /// A tile: its name, its figure, a note and, when it has one, a curve.
    pub(super) fn dash_tile(
        &self,
        name: String,
        figure: String,
        note: String,
        chart: Option<AnyElement>,
    ) -> Div {
        let p = self.nav.palette;
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .px(px(14.))
            .py(px(9.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .child(
                div()
                    .text_size(theme::font(12.))
                    .text_color(p.muted)
                    .truncate()
                    .child(name),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .text_size(theme::font(21.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .whitespace_nowrap()
                            .child(figure),
                    )
                    // Beside the figure, so a tile without one is no taller
                    // than its text.
                    .child(div().flex_1().min_w_0().h(px(CURVE_HEIGHT)).children(chart)),
            )
            .child(
                div()
                    .text_size(theme::font(12.))
                    .text_color(p.muted)
                    .truncate()
                    .child(note),
            )
    }

    /// A tile with its subject's icon in the corner.
    fn dash_icon(&self, tile: Div, glyph: &'static str, color: Hsla) -> Div {
        tile.relative().child(
            div()
                .absolute()
                .top(px(9.))
                .right(px(12.))
                .child(icon(glyph, color).size(px(15.))),
        )
    }

    /// A tile that leads to a tab of the Localhost page.
    fn dash_link(&self, tile: Div, tab: &'static str, cx: &mut Context<Self>) -> AnyElement {
        let p = self.nav.palette;
        let id = SharedString::from(format!("stack-tile-{tab}"));
        tile.id(id.clone())
            .relative()
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover))
            .child(anchor_probe(id, self.nav.anchors.clone()))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.desk_open("stack", tab, cx);
                cx.notify();
            }))
            .into_any_element()
    }

    /// The Overview's tiles.
    pub(super) fn stack_tiles(
        &self,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let p = self.nav.palette;
        let load = &self.nav.stack_load;
        let cards = units(&view.servers);
        let running = cards.iter().filter(|u| u.server.state == "running").count();
        let missing = label("format.missing");
        let total = load.total;
        // Headroom above the peak: steady memory reads as a line, not a block.
        let memory_top = (load.total_memory.peak().unwrap_or(0.) * 1.25).max(1.);
        let peak = |value: Option<String>| {
            value.map_or_else(String::new, |value| tr!("stack.dash.peak", value = value))
        };
        let servers = self.dash_tile(
            label("stack.servers"),
            theme::count(running as f64),
            tr!("stack.dash.ofRunning", total = cards.len()),
            None,
        );
        let cpu = self.dash_tile(
            label("common.resource.cpu"),
            total.map_or_else(|| missing.clone(), |t| percent(t.cpu)),
            peak(load.total_cpu.peak().map(percent)),
            Some(load.total_cpu.draw(5., p.cpu)),
        );
        let memory = self.dash_tile(
            label("common.resource.memory"),
            total.map_or_else(|| missing.clone(), |t| theme::bytes(t.memory as f64, false)),
            peak(load.total_memory.peak().map(|m| theme::bytes(m, false))),
            Some(load.total_memory.draw(memory_top, p.memory)),
        );
        let figures = view.figures.as_ref();
        let bytes = |size: Option<u64>| {
            size.map_or_else(|| missing.clone(), |size| theme::bytes(size as f64, false))
        };
        let requests = self.stack_requests_tile(view);
        let issues = self.stack_issues_tile();
        let projects = self.stack_projects_tile(view);
        let databases = self.stack_databases_tile(view);
        let disk = self.dash_tile(
            label("stack.dash.disk"),
            bytes(figures.map(|f| f.disk)),
            label("stack.dash.withoutProjects"),
            None,
        );
        let found = self.held.dev_findings.get().is_some_and(|f| !f.is_empty());
        let issues = self.dash_icon(
            issues,
            "DiagnoseIcon",
            if found { p.danger } else { p.battery },
        );
        let projects = self.dash_icon(projects, "CodeIcon", p.accent);
        vec![
            self.dash_icon(servers, "ServerIcon", p.battery)
                .into_any_element(),
            self.dash_icon(cpu, "CpuIcon", p.cpu).into_any_element(),
            self.dash_icon(memory, "MemoryIcon", p.memory)
                .into_any_element(),
            self.dash_icon(requests, "PulseIcon", p.accent)
                .into_any_element(),
            self.dash_link(issues, "problems", cx),
            self.dash_link(projects, "projects", cx),
            self.dash_icon(databases, "LayersIcon", p.network)
                .into_any_element(),
            self.dash_icon(disk, "DiskIcon", p.io).into_any_element(),
        ]
    }

    fn stack_requests_tile(&self, view: &DevStackView) -> Div {
        let figures = view.figures.as_ref();
        self.dash_tile(
            label("stack.dash.requests"),
            figures.map_or_else(
                || label("format.missing"),
                |f| theme::count(f.hours.iter().sum::<u64>() as f64),
            ),
            figures.map_or_else(String::new, |f| {
                tr!("stack.dash.failed", value = theme::count(f.failed as f64))
            }),
            figures.map(|f| {
                let hours: Vec<_> = f.hours.iter().map(|n| Some(*n as f64)).collect();
                let top = hours.iter().flatten().copied().fold(1., f64::max);
                curve(hours, top, self.nav.palette.accent)
            }),
        )
    }

    fn stack_issues_tile(&self) -> Div {
        let found = self.held.dev_findings.get().map(Vec::len);
        self.dash_tile(
            label("stack.problems"),
            found.map_or_else(|| label("format.missing"), |n| theme::count(n as f64)),
            label(match found {
                None => "stack.checking",
                Some(0) => "stack.noProblems",
                Some(_) => "stack.dash.seeIssues",
            }),
            None,
        )
    }

    fn stack_projects_tile(&self, view: &DevStackView) -> Div {
        let domain = match (view.test_names, &view.settings) {
            (Some(true), Some(settings)) => settings.domain.as_str(),
            _ => "localhost",
        };
        self.dash_tile(
            label("stack.sites"),
            theme::count(
                view.sites
                    .iter()
                    .filter(|s| super::stack_table::is_build(s, view))
                    .count() as f64,
            ),
            format!("*.{domain}"),
            None,
        )
    }

    fn stack_databases_tile(&self, view: &DevStackView) -> Div {
        let software = view
            .software_of("database")
            .map(|(name, version)| format!("{name} {version}").trim().to_owned());
        self.dash_tile(
            label("stack.dash.databases"),
            view.figures.as_ref().and_then(|f| f.database).map_or_else(
                || label("format.missing"),
                |size| theme::bytes(size as f64, false),
            ),
            software.unwrap_or_default(),
            None,
        )
    }

    /// The figures over the projects; the local domain's leads to its
    /// switch in Config.
    pub(super) fn stack_project_tiles(
        &self,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut tiles = vec![
            self.stack_projects_tile(view).into_any_element(),
            self.stack_requests_tile(view).into_any_element(),
            self.dash_link(self.stack_issues_tile(), "problems", cx),
        ];
        if let Some(settings) = &view.settings {
            let on = view.test_names == Some(true);
            let mut note = vec![label(if on {
                "stack.localDomain.active"
            } else {
                "stack.localDomain.inactive"
            })];
            if on && view.https_trusted == Some(true) {
                note.push(label("stack.localDomain.httpsActive"));
            }
            let tile = self.dash_tile(
                label("stack.localDomain.title"),
                format!(".{}", settings.domain),
                note.join(" · "),
                None,
            );
            tiles.push(self.dash_link(tile, "settings", cx));
        }
        tiles.push(self.stack_databases_tile(view).into_any_element());
        tiles
    }

    /// When the first of the running servers started.
    pub(super) fn stack_up_since(&self) -> Option<i64> {
        self.nav.stack_load.total?.born
    }
}

#[cfg(test)]
mod tests {
    use super::{Proc, StackLoad, load_of, load_of_all, units};
    use crate::commands::DevServer;

    fn proc(pid: u32, ppid: u32, cpu: f64, memory: u64, born: i64) -> Proc {
        Proc {
            pid,
            ppid,
            cpu,
            memory,
            born,
        }
    }

    #[test]
    fn a_server_counts_the_processes_it_started_but_not_older_ones() {
        let procs = [
            proc(10, 1, 1.0, 100, 1_000),
            // Apache's child, and its own child.
            proc(11, 10, 2.0, 200, 1_100),
            proc(12, 11, 0.5, 50, 1_200),
            // Started before PID 10 was given out again: not its child.
            proc(13, 10, 9.0, 900, 500),
            proc(14, 1, 7.0, 700, 1_000),
        ];
        let load = load_of(&procs, 10).unwrap();
        assert!((load.cpu - 3.5).abs() < 1e-9);
        assert_eq!(load.memory, 350);
        assert_eq!(load.born, Some(1_000));
        assert_eq!(load_of(&procs, 99), None);
        let pool = load_of_all(&procs, &[10, 14, 99]).unwrap();
        assert!((pool.cpu - 10.5).abs() < 1e-9, "a pool adds up its workers");
        assert_eq!(pool.born, Some(1_000));
        assert_eq!(load_of_all(&procs, &[99]), None);
    }

    #[test]
    fn totals_add_the_running_servers_and_curves_keep_a_minute() {
        let servers = units(&[
            DevServer {
                name: "apache".into(),
                state: "running".into(),
                pid: Some(10),
                ..DevServer::default()
            },
            DevServer {
                name: "database".into(),
                state: "stopped".into(),
                pid: Some(14),
                ..DevServer::default()
            },
        ]);
        let procs = [proc(10, 1, 1.0, 100, 1_000), proc(14, 1, 7.0, 700, 900)];
        let mut load = StackLoad::default();
        for seq in 0..70 {
            load.sample(&servers, &procs, seq);
        }
        load.sample(&servers, &procs, 69);
        let total = load.total.unwrap();
        assert!(
            (total.cpu - 1.0).abs() < 1e-9,
            "a stopped server counts for nothing"
        );
        assert_eq!(total.memory, 100);
        assert_eq!(load.total_cpu.samples().len(), super::POINTS);
        assert_eq!(
            load.cpu["apache"].samples().len(),
            super::POINTS,
            "the same snapshot again adds no point"
        );
        assert!(!load.loads.contains_key("database"));
        load.sample(&servers[..1], &procs, 70);
        assert!(
            !load.cpu.contains_key("database"),
            "a server no longer listed goes"
        );
    }
}
