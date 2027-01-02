//! The Localhost page's Overview (how the server stands, the tiles and a
//! table of the servers) and its Projects tab, each with a pane for the row
//! selected: a server's figures and processes; a project's address, PHP and
//! folder.

use super::desk::{DeskCell, DeskColumn, DeskGroup, DeskPane, DeskRow};
use super::stack_pool::{Unit, units};
use super::*;
use crate::commands::{DevServer, DevSite, DevStackTarget, DevStackView};
use crate::frontend::logos;
use crate::frontend::widgets::{self, Tone};

fn server_key(name: &str) -> String {
    format!("server:{name}")
}

fn site_key(name: &str) -> String {
    format!("site:{name}")
}

/// The projects with the address to show, without its final slash: the
/// local-domain one once the hosts file lists the names, over HTTP while
/// browsers would still warn about the certificate.
/// Whether `site` is one of the user's builds: its folder is in the builds
/// folder. The stack serves its own phpMyAdmin as a site from `bin`: a tool.
pub(super) fn is_build(site: &DevSite, view: &DevStackView) -> bool {
    match view
        .settings
        .as_ref()
        .map(|s| s.www.as_str())
        .filter(|w| !w.is_empty())
    {
        Some(www) => argus_view_logic::welcome::in_builds(&site.folder, www),
        None => site.name != haskone_core::tools::PHPMYADMIN,
    }
}

pub(super) fn addressed(view: &DevStackView) -> Vec<DevSite> {
    let settings = view.settings.as_ref();
    let untrusted =
        settings.is_some_and(|s| s.https_port.is_some()) && view.https_trusted != Some(true);
    view.sites
        .iter()
        .map(|site| {
            let mut site = site.clone();
            if view.test_names == Some(true) && !site.test_address.is_empty() {
                site.address = match settings {
                    Some(s) if untrusted => haskone_core::sites::address(
                        "http",
                        &format!("{}.{}", site.name, s.domain),
                        s.http_port,
                    ),
                    _ => site.test_address.clone(),
                };
            }
            site.address = plain(&site.address);
            site
        })
        .collect()
}

/// An address as it is shown, without the final slash.
fn plain(address: &str) -> String {
    address.trim_end_matches('/').to_owned()
}

/// What a project runs on, when it is not the server's own PHP.
fn runs_on(site: &DevSite) -> Option<String> {
    if site.app_port != 0 && !site.app_command.is_empty() {
        Some(tr!("stack.app.runs", port = site.app_port))
    } else if site.app_port != 0 {
        Some(tr!("stack.app.proxied", port = site.app_port))
    } else if site.php.is_empty() {
        None
    } else if site.php_missing {
        Some(tr!("stack.phpMissing", version = site.php.clone()))
    } else {
        Some(format!("PHP {}", site.php))
    }
}

/// The projects' state: that of the web server that serves them, or of the
/// stack when it lists none.
fn web_state(view: &DevStackView) -> &str {
    let web = |name: &str| matches!(name, "apache" | "nginx");
    let mut states = view.servers.iter().filter(|s| web(&s.name));
    match (states.clone().find(|s| s.state == "running"), states.next()) {
        (Some(server), _) | (None, Some(server)) => &server.state,
        (None, None) if view.running => "running",
        (None, None) => "stopped",
    }
}

/// What a framework's logo name (`haskone_core::frameworks`) stands for, as
/// its makers write it.
fn framework_name(id: &str) -> &str {
    match id {
        "astro" => "Astro",
        "codeigniter" => "CodeIgniter",
        "drupal" => "Drupal",
        "html5" => "HTML",
        "laravel" => "Laravel",
        "nextdotjs" => "Next.js",
        "nodedotjs" => "Node.js",
        "nuxt" => "Nuxt",
        "php" => "PHP",
        "phpmyadmin" => "phpMyAdmin",
        "python" => "Python",
        "symfony" => "Symfony",
        "vite" => "Vite",
        "wordpress" => "WordPress",
        other => other,
    }
}

/// A server's name and version as people write them (`Apache`, `2.4.68`);
/// its own name when it has no other.
fn called(view: &DevStackView, server: &str) -> (String, String) {
    view.software_of(server)
        .unwrap_or_else(|| (server.to_owned(), String::new()))
}

fn column(name: String, width: Option<f32>, figures: bool, least: f32) -> DeskColumn {
    DeskColumn {
        name,
        width,
        figures,
        least,
    }
}

fn server_state(state: &str) -> (String, &'static str) {
    let tone = match state {
        "running" => "ok",
        "starting" | "restarting" | "stopping" => "busy",
        "failed" => "warn",
        _ => "off",
    };
    let text = match state {
        "running" | "stopped" | "starting" | "restarting" | "stopping" | "failed" => {
            label(&format!("stack.state.{state}"))
        }
        other => other.to_owned(),
    };
    (text, tone)
}

fn ports(unit: &Unit) -> Option<String> {
    match (unit.server.port, unit.last_port) {
        (Some(first), Some(last)) => Some(tr!("stack.pool.ports", first = first, last = last)),
        (Some(port), None) => Some(tr!("stack.port", port = port)),
        _ => None,
    }
}

impl Desktop {
    pub(super) fn stack_overview(
        &mut self,
        view: &DevStackView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let servers = units(&view.servers);
        let mut above = vec![self.stack_status(view)];
        let problem = if view.cli_found {
            view.problem.clone()
        } else {
            Some(label("stack.noCli"))
        };
        above.extend(problem.map(|text| self.desk_note(text, true)));
        let tiles = self.stack_tiles(view, cx);
        let tiles = self.desk_tiles("stack", tiles, window);
        above.extend(tiles);
        above.extend(self.stack_panels(&servers, view, window));
        let mut groups = vec![DeskGroup {
            title: label("stack.servers"),
            rows: servers
                .iter()
                .map(|unit| self.stack_server_row(unit, view))
                .collect(),
            controls: Vec::new(),
            empty: String::new(),
        }];
        // The builds other devices can open, then the tools; all the
        // builds have a tab of their own.
        let sites = addressed(view);
        for (title, shared) in [("stack.sharedSites", true), ("stack.toolSites", false)] {
            let rows: Vec<DeskRow> = sites
                .iter()
                .enumerate()
                .filter(|(_, site)| {
                    if shared {
                        !site.shared.is_empty()
                    } else {
                        !is_build(site, view)
                    }
                })
                .map(|(index, site)| self.stack_build_row(index, site, view, cx))
                .collect();
            if !rows.is_empty() {
                groups.push(DeskGroup {
                    title: label(title),
                    rows,
                    controls: Vec::new(),
                    empty: String::new(),
                });
            }
        }
        let selected = self.desk("stack").selected.clone();
        let pane = selected.and_then(|key| {
            if let Some(unit) = servers.iter().find(|u| server_key(&u.server.name) == key) {
                return Some(self.stack_server_pane(unit, view, cx));
            }
            let index = sites.iter().position(|site| site_key(&site.name) == key)?;
            Some(self.stack_site_pane(index, &sites[index], view, cx))
        });
        let columns = vec![
            column(label("common.status"), Some(130.), false, 420.),
            column(label("performance.disk.page.details"), None, false, 560.),
            column(label("stack.dash.lastMinute"), Some(150.), false, 900.),
            column(label("common.resource.cpu"), Some(84.), true, 640.),
            column(label("common.resource.memory"), Some(100.), true, 720.),
        ];
        self.desk_table("stack", above, columns, groups, pane, window, cx)
    }

    /// The server's state in words, where it answers and since when.
    fn stack_status(&self, view: &DevStackView) -> AnyElement {
        let (state, tone) = if view.stopping {
            ("stopping", "busy")
        } else if view.starting {
            ("starting", "busy")
        } else if view.running {
            ("running", "ok")
        } else {
            ("stopped", "off")
        };
        let mut note = Vec::new();
        if state == "running" {
            let port = view.settings.as_ref().map_or(80, |s| s.http_port);
            note.push(plain(&haskone_core::sites::address(
                "http",
                "localhost",
                port,
            )));
            if let Some(born) = self.stack_up_since() {
                let up = (super::stack_dash::now_ms() - born).max(0);
                note.push(format!(
                    "{} {}",
                    label("stack.dash.upTime"),
                    super::history::duration_label(up)
                ));
            }
        }
        self.desk_status(
            label(&format!("stack.status.{state}")),
            tone,
            note.join(" · "),
        )
    }

    pub(super) fn stack_projects(
        &mut self,
        view: &DevStackView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let sites = addressed(view);
        // The builds, then the tools the stack serves as sites (phpMyAdmin);
        // a row keeps its index in `sites` for its pane and buttons.
        let rows = |build: bool, cx: &mut Context<Self>| -> Vec<DeskRow> {
            sites
                .iter()
                .enumerate()
                .filter(|(_, site)| is_build(site, view) == build)
                .map(|(index, site)| self.stack_site_row(index, site, view, cx))
                .collect()
        };
        let mut groups = vec![DeskGroup {
            title: label("stack.sites"),
            rows: rows(true, cx),
            controls: Vec::new(),
            empty: tr!("stack.noSites"),
        }];
        let tools = rows(false, cx);
        if !tools.is_empty() {
            groups.push(DeskGroup {
                title: label("stack.toolSites"),
                rows: tools,
                controls: Vec::new(),
                empty: String::new(),
            });
        }
        let selected = self.desk("stack").selected.clone();
        let pane = selected.and_then(|key| {
            let index = sites.iter().position(|site| site_key(&site.name) == key)?;
            Some(self.stack_site_pane(index, &sites[index], view, cx))
        });
        let columns = vec![
            column(label("common.status"), Some(120.), false, 600.),
            column(label("stack.builtWith"), Some(130.), false, 1000.),
            column(label("stack.runsOn"), Some(170.), false, 860.),
            column(label("details.inspector.address"), None, false, 740.),
            column(String::new(), Some(230.), false, 0.),
        ];
        let tiles = self.stack_project_tiles(view, cx);
        let mut above: Vec<AnyElement> = self
            .desk_tiles("stack", tiles, window)
            .into_iter()
            .collect();
        let failed = view.studio_install.as_ref().and_then(|i| i.error.clone());
        above.extend(failed.map(|reason| {
            let text = tr!("stack.studioFailed", reason = reason);
            self.desk_note(text, true)
        }));
        self.desk_table("stack", above, columns, groups, pane, window, cx)
    }

    /// The Projects tab's buttons, beside the tabs: Start or Stop, then New
    /// project (or its name box) and the projects folder.
    pub(super) fn stack_project_actions(
        &self,
        power: AnyElement,
        view: &DevStackView,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let folder = self
            .btn(
                "stack-projects-folder",
                label("stack.openProjects"),
                Some("FolderOpenIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.stack_open(DevStackTarget::Projects, window, cx)
            }))
            .into_any_element();
        let mut actions = vec![power];
        actions.extend(self.stack_new_project_controls(folder, view.set_up, window, cx));
        actions
    }

    fn stack_server_row(&self, unit: &Unit, view: &DevStackView) -> DeskRow {
        let server = &unit.server;
        let (state, tone) = server_state(&server.state);
        let load = self.stack_server_load(server);
        let mut facts = Vec::new();
        // Why it failed says more than its port.
        facts.extend(server.reason.clone());
        let (name, version) = called(view, &server.name);
        facts.extend((!version.is_empty()).then_some(version));
        facts.extend(ports(unit));
        if unit.count > 1 {
            facts.push(tr!("stack.pool.processes", count = unit.count));
        }
        let facts = facts.join(" · ");
        DeskRow {
            nested: false,
            key: server_key(&server.name),
            icon: self.stack_server_icon(&server.name, view),
            name,
            terms: vec![server.name.clone(), state.clone(), facts.clone()],
            cells: vec![
                DeskCell::state(state, tone),
                DeskCell::text(facts),
                self.stack_server_curve(server)
                    .filter(|_| load.is_some())
                    .map_or_else(DeskCell::none, |curve| {
                        DeskCell::drawing(curve.draw(5., self.nav.palette.cpu))
                    }),
                load.map_or_else(DeskCell::none, |l| {
                    DeskCell::heat(super::stack_dash::percent(l.cpu), "cpu", l.cpu)
                }),
                load.map_or_else(DeskCell::none, |l| {
                    let bytes = l.memory as f64;
                    DeskCell::heat(theme::bytes(bytes, false), "mem", bytes)
                }),
            ],
            button: None,
        }
    }

    /// The logo of what a server runs; the product's own for its AI.
    pub(super) fn stack_server_icon(&self, name: &str, view: &DevStackView) -> AnyElement {
        if name == haskone_core::freellmapi::PROGRAM {
            return widgets::logo(20.).into_any_element();
        }
        let local_ai = haskone_core::ai_programs::server(name).is_some();
        self.stack_logo(
            logos::for_server(name, &view.database),
            if local_ai { "ChipIcon" } else { "LayersIcon" },
        )
    }

    fn stack_server_pane(
        &self,
        unit: &Unit,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> DeskPane {
        let server = &unit.server;
        let p = self.nav.palette;
        let load = self.stack_server_load(server);
        let (name, version) = called(view, &server.name);
        let mut facts = Vec::new();
        if !version.is_empty() {
            facts.push((label("details.version"), version));
        }
        facts.extend(ports(unit).map(|ports| (label("details.inspector.address"), ports)));
        if let Some(pid) = server.pid {
            facts.push((label("processes.column.pid.label"), pid.to_string()));
        }
        if unit.count > 1 {
            facts.push((
                label("performance.cpu.processes"),
                theme::count(unit.count as f64),
            ));
        }
        if let Some(load) = load {
            facts.push((
                label("common.resource.cpu"),
                super::stack_dash::percent(load.cpu),
            ));
            facts.push((
                label("common.resource.memory"),
                theme::bytes(load.memory as f64, false),
            ));
            facts.extend(load.born.map(|born| {
                let up = (super::stack_dash::now_ms() - born).max(0);
                (
                    label("stack.dash.upTime"),
                    super::history::duration_label(up),
                )
            }));
        }
        let mut more = Vec::new();
        if let Some(curve) = self.stack_server_curve(server) {
            more.push(self.desk_curve(label("common.resource.cpu"), curve.draw(5., p.cpu)));
        }
        if let Some(reason) = &server.reason {
            more.push(
                div()
                    .text_color(p.danger)
                    .child(reason.clone())
                    .into_any_element(),
            );
        }
        if server.restarts > 0 {
            more.push(
                div()
                    .text_color(p.muted)
                    .child(tr!("stack.restarts", count = server.restarts))
                    .into_any_element(),
            );
        }
        let mut buttons = Vec::new();
        if let (Some(pid), Some(born)) = (server.pid, load.and_then(|l| l.born)) {
            buttons.push(self.desk_show_process("stack-server-show", pid, born, cx));
        }
        if !buttons.is_empty() {
            more.push(self.desk_buttons(buttons));
        }
        DeskPane {
            icon: self.stack_server_icon(&server.name, view),
            name,
            about: server_state(&server.state).0,
            facts,
            more,
        }
    }

    /// Leads to a process on the process page.
    pub(super) fn desk_show_process(
        &self,
        id: &'static str,
        pid: u32,
        born: i64,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.btn(
            id,
            label("stack.ai.tab.show"),
            Some("GoToIcon"),
            Tone::Plain,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.reveal_process_payload(json!({"pid": pid, "createTime": born}), window, cx)
        }))
        .into_any_element()
    }

    fn stack_site_row(
        &self,
        index: usize,
        site: &DevSite,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> DeskRow {
        let (state, tone) = server_state(web_state(view));
        // Files alone are the web server's; the rest runs on PHP.
        let served_by = runs_on(site).unwrap_or_else(|| {
            let web = |s: &&DevServer| matches!(s.name.as_str(), "apache" | "nginx");
            let files = site.framework == "html5" || site.app_detected;
            let server = match view.servers.iter().find(web) {
                Some(web) if files => web.name.as_str(),
                _ => "php",
            };
            let (name, version) = called(view, server);
            format!("{name} {version}").trim().to_owned()
        });
        let framework = framework_name(&site.framework).to_owned();
        let tip = label("stack.open");
        let address = site.address.clone();
        let open = self
            .btn(
                SharedString::from(format!("stack-site-open-{index}")),
                SharedString::default(),
                Some("ExternalIcon"),
                Tone::Ghost,
            )
            .accessibility_label(tip.clone())
            .tooltip(move |window, cx| widgets::tooltip(tip.clone(), window, cx))
            .on_click(cx.listener(move |this, _, window, cx| {
                // Opening a project is not selecting its row.
                cx.stop_propagation();
                this.stack_open(DevStackTarget::Address(address.clone()), window, cx)
            }))
            .into_any_element();
        DeskRow {
            nested: false,
            key: site_key(&site.name),
            icon: self.stack_logo(Some(site.framework.as_str()), "CodeIcon"),
            name: site.name.clone(),
            terms: vec![site.address.clone(), framework.clone(), served_by.clone()],
            cells: vec![
                DeskCell::state(state, tone),
                DeskCell::text(framework),
                DeskCell::text(served_by),
                DeskCell::text(site.address.clone()),
                DeskCell::buttons(self.stack_site_open_in(index, site, view, cx)),
            ],
            button: Some(open),
        }
    }

    /// A shared build or a tool in the Overview, in the servers' columns.
    fn stack_build_row(
        &self,
        index: usize,
        site: &DevSite,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> DeskRow {
        let mut row = self.stack_site_row(index, site, view, cx);
        let framework = framework_name(&site.framework);
        // Where other devices find it, when it is shared.
        let address = if site.shared.is_empty() {
            &site.address
        } else {
            &site.shared
        };
        let facts = [framework, address.as_str()]
            .into_iter()
            .filter(|fact| !fact.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        row.cells.truncate(1);
        row.cells.extend([
            DeskCell::text(facts),
            DeskCell::none(),
            DeskCell::none(),
            DeskCell::none(),
        ]);
        row
    }

    fn stack_site_pane(
        &self,
        index: usize,
        site: &DevSite,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> DeskPane {
        let php = view.services.iter().find(|s| s.id == "php");
        let mut facts = vec![(label("details.inspector.address"), site.address.clone())];
        if !site.shared.is_empty() {
            facts.push((label("stack.onNetwork"), site.shared.clone()));
        }
        if !site.folder.is_empty() {
            facts.push((label("stack.folder"), site.folder.clone()));
        }
        // A Node app has no PHP to pick: the pane runs it instead.
        let picker = if site.app_port != 0 || site.app_detected {
            Some(self.stack_site_app(index, site, cx))
        } else {
            self.stack_site_php(index, php, site, cx)
        };
        let open_tone = if web_state(view) == "running" {
            Tone::Accent
        } else {
            Tone::Plain
        };
        let target = |id: &str, key: &str, glyph: &str, tone, target: DevStackTarget| {
            self.btn(
                SharedString::from(format!("stack-pane-{id}")),
                label(key),
                Some(glyph),
                tone,
            )
            .on_click(
                cx.listener(move |this, _, window, cx| this.stack_open(target.clone(), window, cx)),
            )
            .into_any_element()
        };
        let buttons = vec![
            target(
                "open",
                "stack.openLocalhost",
                "GlobeIcon",
                open_tone,
                DevStackTarget::Address(site.address.clone()),
            ),
            target(
                "folder",
                "stack.folder",
                "FolderOpenIcon",
                Tone::Plain,
                DevStackTarget::Folder(Some(site.name.clone())),
            ),
        ];
        let mut more = vec![self.desk_buttons(buttons)];
        more.extend(picker.map(|picker| self.desk_buttons(vec![picker])));
        DeskPane {
            icon: self.stack_logo(Some(site.framework.as_str()), "CodeIcon"),
            name: site.name.clone(),
            about: runs_on(site).unwrap_or_else(|| tr!("stack.phpDefaultPlain")),
            facts,
            more,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{addressed, server_state, web_state};
    use crate::commands::{DevServer, DevSite, DevStackView};

    #[test]
    fn projects_are_as_their_web_server_is() {
        let server = |name: &str, state: &str| DevServer {
            name: name.into(),
            state: state.into(),
            ..DevServer::default()
        };
        let mut view = DevStackView {
            running: true,
            ..DevStackView::default()
        };
        assert_eq!(web_state(&view), "running");
        view.servers = vec![server("database", "running"), server("apache", "failed")];
        assert_eq!(web_state(&view), "failed");
        view.servers.push(server("nginx", "running"));
        assert_eq!(web_state(&view), "running");
    }

    #[test]
    fn a_project_shows_its_local_domain_only_once_the_names_work() {
        let site = DevSite {
            name: "contoso".into(),
            address: "http://contoso.localhost/".into(),
            test_address: "https://contoso.test/".into(),
            ..DevSite::default()
        };
        let mut view = DevStackView {
            sites: vec![site],
            ..DevStackView::default()
        };
        assert_eq!(addressed(&view)[0].address, "http://contoso.localhost");
        view.settings = Some(crate::dev_page::DevSettings {
            http_port: 8080,
            https_port: Some(443),
            domain: "test".into(),
            ..Default::default()
        });
        view.test_names = Some(true);
        view.https_trusted = Some(false);
        assert_eq!(addressed(&view)[0].address, "http://contoso.test:8080");
        view.https_trusted = Some(true);
        assert_eq!(addressed(&view)[0].address, "https://contoso.test");
    }

    #[test]
    fn a_state_the_app_does_not_know_is_shown_as_it_is() {
        assert_eq!(server_state("draining"), ("draining".to_owned(), "off"));
        assert_eq!(server_state("failed").1, "warn");
    }
}
