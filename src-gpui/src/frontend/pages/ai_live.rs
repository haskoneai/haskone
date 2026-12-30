//! The Intelligence page's Overview, laid out as the Performance page is:
//! the AI programs that run as a list with a small live chart each, all of
//! them together last, and the selected one's charts and figures beside
//! it. The charts move as the Performance page's do; their samples come
//! from `ai_load`.

use std::time::Instant;

use super::ai_activity::{called, described, program_key, short_count};
use super::ai_load::{ALL, Measure, Program};
use super::*;
use crate::frontend::charts::{ChartHeight, Line, Look, MetricFormat, Scale};
use crate::frontend::layout::anchor_probe;
use argus_view_logic::desk_table;
use argus_view_logic::section_search;

/// The row of all programs together: what no selection means.
const TOGETHER: &str = "all";
const ROW: f32 = 58.;
const GAP: f32 = 4.;
const LIST: f32 = 268.;
/// Below this page width the list goes over the charts.
const BESIDE: f32 = 760.;

/// What the list says of one program, or of all.
struct Figures {
    cpu: f64,
    memory: f64,
}

impl Desktop {
    pub(super) fn ai_overview(
        &mut self,
        status: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        self.charts.captions_inside.set(false);
        let load = &self.nav.ai_load;
        let programs = load.programs.clone();
        let all = Figures {
            cpu: load.cpu_now(),
            memory: load.memory_now() as f64,
        };
        // haskone AI leads the list, and shows until another is picked.
        let router = haskone_core::catalog::ai_router_name();
        let own = |program: &&Program| called(program.known) == router;
        let picked = self
            .desk("ai")
            .selected
            .clone()
            .or_else(|| programs.iter().find(own).map(program_key));
        let current = programs.iter().find(|p| Some(program_key(p)) == picked);

        // The search leaves out programs, never the row of all of them.
        let tokens = section_search::parse_query(&self.process.query);
        let lines: Vec<desk_table::Line> = programs
            .iter()
            .map(|program| desk_table::Line {
                keys: Vec::new(),
                terms: vec![
                    called(program.known),
                    program.known.name.to_owned(),
                    described(program.known),
                ],
            })
            .collect();
        let found = desk_table::order("", &lines, &tokens, None);

        let mut rows: Vec<_> = found
            .into_iter()
            .map(|at| {
                let program = &programs[at];
                (
                    program_key(program),
                    self.ai_program_icon(Some(program.known), program.pid, cx),
                    called(program.known),
                    program.known.id,
                    Figures {
                        cpu: program.cpu,
                        memory: program.memory as f64,
                    },
                )
            })
            .collect();
        if let Some(at) = rows.iter().position(|row| row.2 == router) {
            rows[..=at].rotate_right(1);
        }
        // The sum of the rows comes under them.
        rows.push((
            TOGETHER.to_owned(),
            self.glyph("SparkleIcon"),
            label("stack.ai.tab.allPrograms"),
            ALL,
            all,
        ));
        self.desk_drawn("ai", rows.iter().map(|row| row.0.clone()).collect());

        let selected = current.map_or_else(|| TOGETHER.to_owned(), program_key);
        let at = rows.iter().position(|row| row.0 == selected);
        // The mark slides to the row selected, as on the Performance page.
        let mark = window.use_keyed_state("ai-rail-mark", cx, |_, _| {
            performance::rail::RailMotion::default()
        });
        let now = Instant::now();
        let animate = !cx.reduce_motion();
        let mark = at.map(|at| {
            let (top, moving) = mark.update(cx, |mark, _| {
                let top = mark.mark_top(&selected, px(at as f32 * (ROW + GAP)), animate, now);
                (top, mark.moving(now))
            });
            if moving {
                window.request_animation_frame();
            }
            div()
                .absolute()
                .left_0()
                .right(px(scrollbar::SIZE))
                .top(top)
                .h(px(ROW))
                .border_1()
                .border_color(p.stroke)
                .rounded(px(6.))
                .bg(p.layer_strong)
                .child(
                    div()
                        .absolute()
                        .left(px(-1.))
                        .top(px((ROW - 20.) / 2.))
                        .w(px(3.))
                        .h(px(18.))
                        .rounded(px(2.))
                        .bg(p.accent),
                )
        });
        let rows: Vec<AnyElement> = rows
            .into_iter()
            .map(|(key, icon, name, id, figures)| {
                let on = key == selected;
                self.ai_rail_row(key, icon, name, id, &figures, on, cx)
            })
            .collect();
        let none = programs.is_empty().then(|| {
            div()
                .px(px(12.))
                .py(px(8.))
                .text_color(p.muted)
                .child(label(if self.nav.ai_load.sampled() {
                    "stack.ai.tab.noPrograms"
                } else {
                    "stack.ai.looking"
                }))
        });
        let beside = self.desk_width("ai", window) >= BESIDE;
        let scroll = self.section_rail("ai").scroll_handle();
        let list = div()
            .id("ai-programs")
            .track_scroll(&scroll)
            .relative()
            .flex_shrink_0()
            .when(beside, |d| d.w(px(LIST)).h_full())
            .when(!beside, |d| d.w_full().max_h(relative(0.36)))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .pr(px(scrollbar::SIZE))
            .children(mark)
            .children(rows)
            .children(none);
        let detail = self.ai_live_detail(current, cx);
        div()
            .size_full()
            .min_h_0()
            .px(px(12.))
            .pb(px(12.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(div().flex_shrink_0().child(status))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .when(!beside, |d| d.flex_col())
                    .gap(px(12.))
                    .child(list)
                    .child(detail),
            )
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn ai_rail_row(
        &self,
        key: String,
        icon: AnyElement,
        name: String,
        id: &str,
        figures: &Figures,
        on: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let graph = self.chart_view(
            &format!("ai-preview-{id}"),
            &[Line::new(Measure::Cpu.key(id), p.cpu)],
            Some(Scale::Round {
                floor: 5.,
                unit: "%",
            }),
            px(36.),
            Look::default(),
            cx,
        );
        let sub = format!(
            "{} · {}",
            super::stack_dash::percent(figures.cpu),
            theme::bytes(figures.memory, false)
        );
        let anchor = SharedString::from(format!("ai-row-{key}"));
        gpui_kit::base::Button::new(anchor.clone())
            .accessibility_label(name.clone())
            .line_height(theme::line_height())
            .relative()
            .flex()
            .items_center()
            .justify_start()
            .flex_shrink_0()
            .w_full()
            .h(px(ROW))
            .pl(px(12.))
            .pr(px(8.))
            .gap(px(10.))
            .rounded(px(6.))
            .text_color(p.ink)
            .when(!on, |row| row.hover(move |style| style.bg(p.hover)))
            .child(icon)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .truncate()
                            .font_weight(theme::LABEL_WEIGHT)
                            .child(name),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(theme::font(12.))
                            .text_color(p.muted)
                            .child(sub),
                    ),
            )
            .child(
                div()
                    .w(px(70.))
                    .h(px(38.))
                    .flex_shrink_0()
                    .border_1()
                    .border_color(p.cpu.opacity(0.45))
                    .rounded(px(3.))
                    .overflow_hidden()
                    .child(div().size_full().bg(p.chart_surface).child(graph)),
            )
            .child(anchor_probe(anchor, self.nav.anchors.clone()))
            .on_click(cx.listener(move |this, _, _, cx| {
                let row = Some(key.clone());
                if this.desk_select("ai", row) {
                    cx.notify();
                }
            }))
            .into_any_element()
    }

    /// The selected program's charts and figures, or those of all.
    fn ai_live_detail(&self, program: Option<&Program>, cx: &mut Context<Self>) -> AnyElement {
        let p = self.nav.palette;
        let id = program.map_or(ALL, |program| program.known.id);
        let (title, about) = match program {
            Some(program) => (called(program.known), Some(described(program.known))),
            None => (label("stack.ai.tab.allPrograms"), None),
        };
        let show = program.map(|program| {
            self.desk_show_process("ai-program-show", program.pid, program.born, cx)
        });
        let chart = |measure: Measure, name: &str, color: Hsla, cx: &mut Context<Self>| {
            let (scale, format) = match measure {
                Measure::Memory => (None, MetricFormat::Memory),
                _ => (
                    Some(Scale::Round {
                        floor: 5.,
                        unit: "%",
                    }),
                    MetricFormat::Percent,
                ),
            };
            self.chart_view(
                &format!("ai-{}", measure.name()),
                &[Line::new(measure.key(id), color)],
                scale,
                ChartHeight::Fill,
                Look::boxed(label(name)).format(format).min_height(px(96.)),
                cx,
            )
        };
        let cpu = chart(Measure::Cpu, "common.resource.cpu", p.cpu, cx);
        let gpu = chart(Measure::Gpu, "common.resource.gpu", p.gpu, cx);
        let memory = chart(Measure::Memory, "common.resource.memory", p.memory, cx);
        let figures = match program {
            Some(program) => self.ai_program_figures(program),
            None => self.ai_together_figures(),
        };
        let figures: Vec<AnyElement> = figures
            .into_iter()
            .map(|(name, value)| {
                div()
                    .min_w(px(104.))
                    .child(self.stat_parts(name, value))
                    .into_any_element()
            })
            .collect();
        let half = |chart: AnyElement| div().flex_1().min_w_0().flex().flex_col().child(chart);
        div()
            .id("ai-live")
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(12.))
            .px(px(20.))
            .py(px(16.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .child(self.perf_head(title, about, show))
            .child(
                div()
                    .flex_1()
                    .flex_basis(relative(0.4))
                    .flex()
                    .flex_col()
                    .child(cpu),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .gap(px(16.))
                    .child(half(gpu))
                    .child(half(memory)),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .flex_shrink_0()
                    .gap_x(px(28.))
                    .gap_y(px(12.))
                    .pt(px(4.))
                    .children(figures),
            )
            .children(program.and_then(|program| self.ai_talking_to(program)))
            .into_any_element()
    }

    fn ai_program_figures(&self, program: &Program) -> Vec<(String, String)> {
        let percent = super::stack_dash::percent;
        let up = (super::stack_dash::now_ms() - program.born).max(0);
        let mut figures = vec![
            (label("common.resource.cpu"), percent(program.cpu)),
            (label("common.resource.gpu"), percent(program.gpu)),
            (
                label("common.resource.memory"),
                theme::bytes(program.memory as f64, false),
            ),
            (
                label("performance.cpu.processes"),
                theme::count(program.processes as f64),
            ),
            (
                label("stack.dash.upTime"),
                super::history::duration_label(up),
            ),
        ];
        // Its sessions' tokens, for the agents whose sessions are read.
        let tokens = self.ai_tokens_lately(Some(program.known.id));
        figures.extend(tokens.map(|t| (label("stack.ai.tab.agentTokens"), short_count(t))));
        figures
    }

    fn ai_together_figures(&self) -> Vec<(String, String)> {
        let percent = super::stack_dash::percent;
        let missing = label("format.missing");
        let load = &self.nav.ai_load;
        let figure = |text: String| {
            if load.sampled() {
                text
            } else {
                missing.clone()
            }
        };
        let requests = self
            .held
            .ai_activity
            .get()
            .and_then(|activity| activity.usage.as_ref())
            .map(|used| used.iter().map(|m| m.requests).sum::<u64>());
        vec![
            (
                label("stack.ai.tab.programs"),
                figure(theme::count(load.programs.len() as f64)),
            ),
            (
                label("common.resource.cpu"),
                figure(percent(load.cpu_now())),
            ),
            (
                label("common.resource.gpu"),
                figure(percent(load.gpu_now())),
            ),
            (
                label("common.resource.memory"),
                figure(theme::bytes(load.memory_now() as f64, false)),
            ),
            (
                label("stack.ai.tab.agentTokens"),
                self.ai_tokens_lately(None)
                    .map_or_else(|| missing.clone(), short_count),
            ),
            (
                label("stack.ai.tab.requests"),
                requests.map_or(missing.clone(), |count| theme::count(count as f64)),
            ),
        ]
    }

    /// The tokens of an agent's sessions in the last seven days, or of every
    /// agent's; sessions still being read are not in yet.
    fn ai_tokens_lately(&self, agent: Option<&str>) -> Option<u64> {
        self.held
            .ai_activity
            .get()?
            .sessions
            .iter()
            .filter(|s| agent.is_none_or(|agent| s.agent == agent))
            .filter_map(|s| s.tokens_lately)
            .map(|t| t.input + t.output)
            .reduce(|a, b| a + b)
    }

    /// The AI services the program is connected to now.
    fn ai_talking_to(&self, program: &Program) -> Option<AnyElement> {
        let owners = &self.nav.ai_load.owners;
        let mut services: Vec<&str> = self
            .held
            .ai_activity
            .get()?
            .talks
            .iter()
            .filter(|talk| {
                owners
                    .get(&talk.pid)
                    .is_some_and(|k| k.id == program.known.id)
            })
            .map(|talk| talk.service.as_str())
            .collect();
        services.sort_unstable();
        services.dedup();
        (!services.is_empty()).then(|| {
            div()
                .flex()
                .flex_wrap()
                .flex_shrink_0()
                .gap(px(8.))
                .child(
                    div()
                        .text_color(self.nav.palette.muted)
                        .child(label("stack.ai.tab.talks")),
                )
                .child(services.join(", "))
                .into_any_element()
        })
    }
}
