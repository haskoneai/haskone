//! The log panel under the Localhost page's servers: what every server
//! wrote, newest first (`argus_app::automation::log_look`), with a choice
//! of server and of only what went wrong. The server selected in the table
//! is the one shown.

use super::*;
use crate::app_command::{AppCommand, RequestMeta};
use crate::commands::{DevStackTarget, DevStackView};
use crate::frontend::layout::anchor_probe;
use crate::frontend::widgets::Tone;
use argus_app::automation::log_look::{LogEntry, program_of};

/// The least height the panel is worth; a lower window gives the servers
/// the room, and the Logs button still shows the panel in their place.
const LEAST: f32 = 150.;

#[derive(Default)]
pub(in crate::frontend) struct StackLogs {
    /// Closed with the Logs button.
    hidden: bool,
    /// The program chosen; empty for all.
    program: String,
    wrong: bool,
    /// The entry shown whole, by its time and text.
    open: Option<(Option<i64>, String)>,
    scroll: ScrollHandle,
}

impl Desktop {
    /// The program whose log shows: the selected server's, else the choice.
    fn logs_program(&self) -> String {
        self.desk("stack")
            .selected
            .as_deref()
            .and_then(|row| row.strip_prefix("server:"))
            .map_or_else(
                || self.nav.stack_logs.program.clone(),
                |server| program_of(server).to_owned(),
            )
    }

    pub(super) fn logs_shown(&self) -> bool {
        self.desk("stack").tab == "overview"
            && !self.nav.stack_logs.hidden
            && self.held.dev_stack.get().is_some_and(|view| view.set_up)
    }

    pub(super) fn poll_logs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.logs_shown() {
            return;
        }
        let command = AppCommand::DevStackLogs {
            program: self.logs_program(),
            wrong: self.nav.stack_logs.wrong,
        };
        self.request(
            command,
            Some(Answer::DevStackLogs),
            RequestMeta::default(),
            window,
            cx,
        );
    }

    /// The Logs button: shows the panel, from any tab, or closes it.
    pub(super) fn logs_toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.logs_shown();
        self.desk_open("stack", "overview", cx);
        self.nav.stack_logs.hidden = shown;
        self.poll_logs(window, cx);
        cx.notify();
    }

    fn logs_choose(&mut self, program: String, window: &mut Window, cx: &mut Context<Self>) {
        self.desk_select("stack", None);
        let logs = &mut self.nav.stack_logs;
        logs.program = program;
        logs.open = None;
        logs.scroll.set_offset(Point::default());
        self.poll_logs(window, cx);
    }

    /// Splits the page: the status, the tiles in `tile_rows` rows and the
    /// table keep the height of its `rows` while they can, and the panel takes the rest, never less than
    /// enough to read; on a short page the table gives way first.
    pub(super) fn logs_beside_table(
        table: AnyElement,
        tile_rows: usize,
        rows: usize,
        panel: AnyElement,
    ) -> AnyElement {
        // The status line, the tiles, and the table's header, heading and
        // margins.
        let tall = 56. + tile_rows as f32 * 96. + 92. + rows as f32 * 37.;
        div()
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(tall))
                    .min_h(px(LEAST))
                    .flex_shrink(1.)
                    .child(table),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(LEAST))
                    .px(px(12.))
                    .pb(px(12.))
                    .child(panel),
            )
            .into_any_element()
    }

    pub(super) fn stack_log_panel(
        &self,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let look = self.held.dev_logs.get();
        let program = self.logs_program();
        let wrong = self.nav.stack_logs.wrong;
        let query = self.process.query.trim().to_lowercase();
        let named = |program: &str| {
            view.software_of(program)
                .map_or_else(|| program.to_owned(), |(name, _)| name)
        };
        // The answer to an earlier choice may still show for a moment.
        let entries: Vec<&LogEntry> = look
            .into_iter()
            .flat_map(|look| &look.entries)
            .filter(|e| program.is_empty() || e.program == program)
            .filter(|e| e.wrong || !wrong)
            .filter(|e| {
                query.is_empty()
                    || e.text.to_lowercase().contains(&query)
                    || named(&e.program).to_lowercase().contains(&query)
            })
            .collect();
        let mut choices = vec![(String::new(), label("stack.log.all"))];
        choices.extend(
            look.into_iter()
                .flat_map(|look| &look.programs)
                .map(|program| (program.clone(), named(program))),
        );
        let choice = self.desk_choice(
            "stack-log",
            choices,
            &program,
            |this, program, window, cx| this.logs_choose(program, window, cx),
            cx,
        );
        let only = self
            .btn_small(
                "stack-log-wrong",
                label("stack.log.wrong"),
                Some("DiagnoseIcon"),
                if wrong { Tone::Accent } else { Tone::Plain },
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.nav.stack_logs.wrong = !this.nav.stack_logs.wrong;
                this.nav.stack_logs.scroll.set_offset(Point::default());
                this.poll_logs(window, cx);
                cx.notify();
            }));
        let folder = self
            .btn_small(
                "stack-log-folder",
                label("stack.log.folder"),
                Some("FolderOpenIcon"),
                Tone::Plain,
            )
            .on_click(
                cx.listener(|this, _, window, cx| {
                    this.stack_open(DevStackTarget::Logs, window, cx)
                }),
            );
        let empty = entries.is_empty().then(|| {
            let text = match look {
                None => "stack.checking",
                Some(_) if wrong || !query.is_empty() => "stack.log.noMatch",
                Some(_) => "stack.log.none",
            };
            div()
                .px(px(16.))
                .py(px(12.))
                .text_color(p.muted)
                .child(label(text))
        });
        let today = super::stack_dash::now_ms();
        let rows: Vec<AnyElement> = entries
            .into_iter()
            .enumerate()
            .map(|(at, entry)| self.stack_log_row(at, entry, named(&entry.program), today, cx))
            .collect();
        let scroll = self.nav.stack_logs.scroll.clone();
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .rounded(px(8.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(8.))
                    .px(px(12.))
                    .py(px(6.))
                    .border_b_1()
                    .border_color(p.stroke)
                    .child(
                        div()
                            .font_weight(theme::LABEL_WEIGHT)
                            .text_color(p.accent)
                            .child(label("stack.logs")),
                    )
                    .child(choice)
                    .child(only)
                    .child(div().ml_auto().child(folder)),
            )
            .child(
                div()
                    .id("stack-log-content")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .pr(px(scrollbar::SIZE))
                    .py(px(4.))
                    .children(empty)
                    .children(rows),
            )
            .child(scrollbar::scrollbar("stack-log-scrollbar", &scroll, p.dark))
            .into_any_element()
    }

    /// One entry on a line of its own; a click shows all of it, and copies
    /// it from there.
    fn stack_log_row(
        &self,
        at: usize,
        entry: &LogEntry,
        name: String,
        today: i64,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let key = (entry.at, entry.text.clone());
        let open = self.nav.stack_logs.open.as_ref() == Some(&key);
        let id = SharedString::from(format!("stack-log-row-{at}"));
        let shown = if open {
            entry.text.clone()
        } else {
            entry.text.lines().next().unwrap_or_default().to_owned()
        };
        let text = div()
            .flex_1()
            .min_w_0()
            .font_family(theme::mono_font())
            .text_color(if entry.wrong { p.danger } else { p.ink })
            .when(!open, |d| d.truncate())
            .when(open, |d| d.whitespace_normal())
            .child(shown.clone());
        let copied = entry.text.clone();
        div()
            .id(id.clone())
            .relative()
            .role(Role::Button)
            .aria_label(shown)
            .flex()
            .gap(px(12.))
            .px(px(12.))
            .py(px(3.))
            .text_size(theme::font(12.))
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover))
            .child(
                div().w(px(120.)).flex_shrink_0().text_color(p.muted).child(
                    entry
                        .at
                        .map(|at| super::history::log_time(at, today))
                        .unwrap_or_default(),
                ),
            )
            .child(
                div()
                    .w(px(110.))
                    .flex_shrink_0()
                    .truncate()
                    .text_color(p.muted)
                    .child(name),
            )
            .child(text)
            .when(open, |d| {
                d.child(
                    self.btn_small(
                        "stack-log-copy",
                        label("common.edit.copy"),
                        Some("CopyIcon"),
                        Tone::Plain,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.copy_text(copied.clone(), label("stack.log.entry"), cx);
                        cx.notify();
                    })),
                )
            })
            .child(anchor_probe(id, self.nav.anchors.clone()))
            .on_click(cx.listener(move |this, _, _, cx| {
                let logs = &mut this.nav.stack_logs;
                logs.open = (logs.open.as_ref() != Some(&key)).then(|| key.clone());
                cx.notify();
            }))
            .into_any_element()
    }
}
