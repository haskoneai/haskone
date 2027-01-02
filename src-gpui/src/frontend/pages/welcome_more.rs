//! More of the Welcome page: a line on what needs attention, quick actions
//! (start or stop the local server, open it, a new build, ask hask), and
//! the builds changed most recently.
use argus_view_logic::welcome::{Attention, Mood, Since, attention, most_recent};

use super::*;
use crate::app_command::{AppCommand, RequestMeta};
use crate::dev_page::{DevSite, DevStackTarget, DevStackView};
use crate::frontend::widgets::{ButtonExt, Tone};

/// How many recent builds the page lists.
const RECENT: usize = 4;

impl Desktop {
    /// What needs attention, in one line that leads to it; a quiet check
    /// mark when nothing does.
    pub(super) fn welcome_attention(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.nav.palette;
        let view = self.held.dev_stack.get();
        let states = view
            .map(|v| {
                v.servers
                    .iter()
                    .map(|s| s.state.as_str())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let crowded = self.snapshot.as_ref().is_some_and(|s| {
            Mood::of(s.system.cpu, s.system.mem_used, s.system.mem_total) == Mood::Crowded
        });
        let found = self.held.dev_findings.get().map(Vec::len);
        let items = attention(states, found, crowded);
        let row = div()
            .id("welcome-attention")
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(14.))
            .py(px(9.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .text_size(theme::font(13.));
        let Some(first) = items.first().copied() else {
            return row
                .child(icon("CheckIcon", self.tone_color("ok")).size(px(16.)))
                .child(
                    div()
                        .text_color(p.muted)
                        .child(label("shell.welcome.attention.none")),
                )
                .into_any_element();
        };
        let text = items
            .iter()
            .map(|item| match item {
                Attention::Failed(count) => tr!("shell.welcome.attention.failed", count = count),
                Attention::Issues(count) => tr!("shell.welcome.attention.issues", count = count),
                Attention::Memory => label("shell.welcome.attention.memory"),
            })
            .collect::<Vec<_>>()
            .join(" · ");
        let (page, tab) = match first {
            Attention::Failed(_) => (Page::Stack, Some("overview")),
            Attention::Issues(_) => (Page::Stack, Some("problems")),
            Attention::Memory => (Page::Processes, None),
        };
        let hover = p.hover;
        row.cursor_pointer()
            .hover(move |s| s.bg(hover))
            .on_click(cx.listener(move |this, _, window, cx| {
                if let Some(tab) = tab {
                    this.desk_open("stack", tab, cx);
                }
                this.act(FrontendAction::Page(page), window, cx);
            }))
            .child(icon("WarningIcon", self.tone_color("warn")).size(px(16.)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(p.ink)
                    .child(text),
            )
            .child(icon("ArrowRightIcon", p.muted).size(px(14.)))
            .into_any_element()
    }

    /// The buttons for what people do most from here.
    pub(super) fn welcome_actions(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = self.held.dev_stack.get();
        let running = view.is_some_and(|v| v.running);
        let can_start = view.is_some_and(|v| v.cli_found && !v.running && !v.starting);
        let can_stop = view.is_some_and(|v| (v.running || v.starting) && !v.stopping);
        let set_up = view.is_some_and(|v| v.cli_found);
        let http = view
            .and_then(|v| v.settings.as_ref())
            .map_or(80, |s| s.http_port);
        let server = if running || can_stop {
            self.btn(
                "welcome-stop",
                tr!("stack.stopNamed", name = label("shell.page.stack")),
                Some("StopIcon"),
                Tone::Plain,
            )
            .inert_dimmed(!can_stop)
            .on_click(cx.listener(|this, _, window, cx| {
                this.nav.stack_busy = true;
                this.request(
                    AppCommand::DevStackStop,
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                );
            }))
        } else {
            self.btn(
                "welcome-start",
                tr!("stack.startNamed", name = label("shell.page.stack")),
                Some("PlayIcon"),
                if can_start { Tone::Accent } else { Tone::Plain },
            )
            .inert_dimmed(!can_start)
            .on_click(cx.listener(|this, _, window, cx| {
                this.nav.stack_busy = true;
                this.request(
                    AppCommand::DevStackStart,
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                );
            }))
        };
        let open = self
            .btn(
                "welcome-open",
                label("stack.openLocalhost"),
                Some("GlobeIcon"),
                if running { Tone::Accent } else { Tone::Plain },
            )
            .inert_dimmed(!running)
            .on_click(cx.listener(move |this, _, window, cx| {
                let address = haskone_core::sites::address("http", "localhost", http);
                this.stack_open(DevStackTarget::Address(address), window, cx);
            }));
        let new = self
            .btn(
                "welcome-new-build",
                label("stack.newProject"),
                Some("PlusIcon"),
                Tone::Plain,
            )
            .inert_dimmed(!set_up)
            .on_click(cx.listener(|this, _, window, cx| {
                this.desk_open("stack", "projects", cx);
                this.act(FrontendAction::Page(Page::Stack), window, cx);
                this.stack_new_project_edit(window, cx);
            }));
        let ask = self
            .btn(
                "welcome-ask-hask",
                label("shell.welcome.actions.askHask"),
                Some("ChatIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.chat_open(window, cx);
            }));
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .child(server)
            .children(self.ai_power(view, Tone::Plain, cx))
            .child(open)
            .child(new)
            .child(ask)
            .into_any_element()
    }

    /// The builds changed most recently, each with its address and when it
    /// changed, to open in the browser or the editor picked last.
    pub(super) fn welcome_recent(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.nav.palette;
        let view = self.held.dev_stack.get()?;
        if !view.cli_found {
            return None;
        }
        // The builds only: not the tools the stack serves as sites.
        let sites: Vec<DevSite> = super::stack_table::addressed(view)
            .into_iter()
            .filter(|s| super::stack_table::is_build(s, view))
            .collect();
        let times: Vec<(&str, u64)> = sites.iter().map(|s| (s.name.as_str(), s.changed)).collect();
        let order = most_recent(&times, RECENT);
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let editor = self.preferred_editor(view);
        let rows: Vec<AnyElement> = order
            .iter()
            .enumerate()
            .map(|(row, &index)| {
                self.welcome_recent_row(row, &sites[index], now, &editor, view, cx)
            })
            .collect();
        let all = self
            .btn(
                "welcome-recent-all",
                label("shell.welcome.recent.all"),
                None,
                Tone::Ghost,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.desk_open("stack", "projects", cx);
                this.act(FrontendAction::Page(Page::Stack), window, cx);
            }));
        let head = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(theme::font(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.ink)
                    .child(label("shell.welcome.recent.title")),
            )
            .child(all);
        let body = if rows.is_empty() {
            div()
                .px(px(14.))
                .py(px(12.))
                .text_size(theme::font(13.))
                .text_color(p.muted)
                .child(label("shell.welcome.recent.none"))
                .into_any_element()
        } else {
            div().flex().flex_col().children(rows).into_any_element()
        };
        Some(
            div()
                .id("welcome-recent")
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(head)
                .child(
                    div()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(p.stroke)
                        .bg(p.layer)
                        .overflow_hidden()
                        .child(body),
                )
                .into_any_element(),
        )
    }

    fn welcome_recent_row(
        &self,
        index: usize,
        site: &DevSite,
        now: u64,
        editor: &crate::dev_page::DevEditor,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let mark = logos::logo(&site.framework, &p).map_or_else(
            || icon("CodeIcon", p.muted).size(px(20.)).into_any_element(),
            |l| l.into_any_element(),
        );
        let when = if site.changed == 0 {
            String::new()
        } else {
            let since = Since::of(now.saturating_sub(site.changed));
            argus_core::i18n::format(
                since.key(),
                &[("count", &since.count() as &dyn std::fmt::Display)],
            )
        };
        let open = {
            let name = site.name.clone();
            self.btn_small(
                SharedString::from(format!("welcome-recent-open-{index}")),
                label("stack.openLocalhost"),
                Some("GlobeIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_site_in(
                    name.clone(),
                    super::stack_editors::BROWSER.to_owned(),
                    window,
                    cx,
                );
            }))
        };
        let edit = {
            let name = site.name.clone();
            let id = editor.id.clone();
            let (text, waits) = self.editor_action(editor, view);
            self.btn_small(
                SharedString::from(format!("welcome-recent-edit-{index}")),
                text,
                Some("CodeIcon"),
                Tone::Plain,
            )
            .inert_dimmed(waits)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_site_in(name.clone(), id.clone(), window, cx);
            }))
        };
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(14.))
            .py(px(8.))
            .when(index > 0, |row| row.border_t_1().border_color(p.stroke))
            .child(div().flex_shrink_0().size(px(20.)).child(mark))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(theme::font(13.))
                            .text_color(p.ink)
                            .truncate()
                            .child(site.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(theme::font(12.))
                            .text_color(p.muted)
                            .truncate()
                            .child(if when.is_empty() {
                                site.address.clone()
                            } else {
                                format!("{} · {when}", site.address)
                            }),
                    ),
            )
            .child(div().flex().gap(px(6.)).child(open).child(edit))
            .into_any_element()
    }
}
