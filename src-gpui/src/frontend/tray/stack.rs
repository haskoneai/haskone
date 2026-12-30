//! The local server and the AI servers in the tray's quick panel: a row each
//! with its state that opens its page, and Start or Stop beside it. While the panel
//! shows, the desktop asks for their state with each sample
//! (`poll_tray_stack`); the Localhost page asks for itself. Without
//! `haskone-dev.exe` beside the app there is nothing to start, so no row.
use super::*;
use crate::app_command::{AppCommand, RequestMeta};
use crate::commands::DevStackView;
use haskone_core::part::Part;

/// What a part of the local stack is doing, as the page's state pill says it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::frontend) enum StackState {
    #[default]
    Stopped,
    Starting,
    Running,
    Stopping,
}

impl StackState {
    pub(in crate::frontend) fn of(view: &DevStackView, part: Part) -> Self {
        let (running, starting, stopping) = match part {
            Part::Web => (view.running, view.starting, view.stopping),
            Part::Ai => (view.ai_running, view.ai_starting, view.ai_stopping),
        };
        if stopping {
            Self::Stopping
        } else if starting {
            Self::Starting
        } else if running {
            Self::Running
        } else {
            Self::Stopped
        }
    }

    /// Its key under `stack.state`.
    pub(in crate::frontend) fn key(self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::Starting => "starting",
            Self::Running => "running",
            Self::Stopping => "stopping",
        }
    }

    /// What its button asks: none while it is changing.
    fn toggle(self) -> Option<StackToggle> {
        match self {
            Self::Stopped => Some(StackToggle::Start),
            Self::Running => Some(StackToggle::Stop),
            Self::Starting | Self::Stopping => None,
        }
    }
}

/// Start or Stop, from the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StackToggle {
    Start,
    Stop,
}

/// The panel's rows: the web server, and the AI servers once installed;
/// while those are paused, the Intelligence page has the way back.
pub(super) fn stack_rows(view: Option<&DevStackView>) -> Vec<(Part, StackState)> {
    let Some(view) = view.filter(|view| view.cli_found) else {
        return Vec::new();
    };
    Part::ALL
        .into_iter()
        .filter(|part| *part == Part::Web || view.has_ai() && !view.ai_paused)
        .map(|part| (part, StackState::of(view, part)))
        .collect()
}

impl Desktop {
    /// While the quick panel shows, and no page is asking already, asks for
    /// the servers' state.
    pub(in crate::frontend) fn poll_tray_stack(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(self.nav.page, Page::Stack | Page::Ai | Page::Chat) {
            return;
        }
        let showing = self
            .tray
            .open
            .as_ref()
            .is_some_and(|open| open.flyout.read(cx).showing(Some(Kind::Panel)));
        if showing {
            self.request(
                AppCommand::DevStack { diagnose: false },
                Some(Answer::DevStack),
                RequestMeta::default(),
                window,
                cx,
            );
        }
    }

    /// Start or Stop from the panel, as the page's buttons do.
    pub(super) fn tray_stack_toggle(
        &mut self,
        part: Part,
        toggle: StackToggle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let command = match (part, toggle) {
            (Part::Web, StackToggle::Start) => AppCommand::DevStackStart,
            (Part::Web, StackToggle::Stop) => AppCommand::DevStackStop,
            (Part::Ai, StackToggle::Start) => AppCommand::DevAiStart,
            (Part::Ai, StackToggle::Stop) => AppCommand::DevAiStop,
        };
        self.nav.stack_busy |= part == Part::Web;
        self.request(command, None, RequestMeta::default(), window, cx);
    }
}

impl Flyout {
    /// A part's row: its icon, name and state, a click away from its page,
    /// then Start or Stop.
    pub(super) fn stack_row(
        &self,
        part: Part,
        state: StackState,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let (name, page, glyph, open_id, toggle_id) = match part {
            Part::Web => (
                label("stack.title"),
                "shell.page.stack",
                "ServerIcon",
                "tray-localhost",
                "tray-stack-toggle",
            ),
            Part::Ai => (
                haskone_core::catalog::ai_router_name(),
                "shell.page.ai",
                "SparkleIcon",
                "tray-ai",
                "tray-ai-toggle",
            ),
        };
        let status = label(&format!("stack.state.{}", state.key()));
        let dot = match state {
            // The page's state pill uses the network colour for "ok".
            StackState::Running => p.network,
            StackState::Stopped => p.faint,
            StackState::Starting | StackState::Stopping => p.accent,
        };
        let open = self
            .pressable(
                open_id,
                tr!("tray.openPage", page = label(page)),
                Ask::Servers(part),
                p.hover,
                cx,
            )
            .flex_1()
            .min_w_0()
            .h(px(32.))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(10.))
            .child(icon(glyph, p.muted).size(px(16.)).flex_shrink_0())
            .child(div().flex_1().min_w_0().truncate().child(name))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(theme::font(12.))
                    .text_color(p.muted)
                    .child(div().size(px(6.)).rounded_full().bg(dot))
                    .child(status),
            );
        let toggle = state.toggle().map(|toggle| {
            let text = label(match toggle {
                StackToggle::Start => "stack.start",
                StackToggle::Stop => "stack.stop",
            });
            self.pressable(
                toggle_id,
                text.clone(),
                Ask::Stack(part, toggle),
                p.hover,
                cx,
            )
            .h(px(28.))
            .px(px(12.))
            .flex()
            .items_center()
            .flex_shrink_0()
            .border_1()
            .border_color(p.stroke_strong)
            .bg(p.control_face)
            .child(text)
        });
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .mx(px(4.))
            .mb(px(8.))
            .pr(px(8.))
            .child(open)
            .children(toggle)
    }
}

#[cfg(test)]
mod tests {
    use super::{StackState, StackToggle, stack_rows};
    use crate::commands::DevStackView;
    use crate::dev_page::DevServer;
    use haskone_core::part::Part;

    #[test]
    fn the_panel_offers_start_or_stop_only_when_the_server_is_at_rest() {
        let mut view = DevStackView {
            cli_found: true,
            ..DevStackView::default()
        };
        assert_eq!(stack_rows(Some(&view)), [(Part::Web, StackState::Stopped)]);
        assert_eq!(StackState::Stopped.toggle(), Some(StackToggle::Start));
        view.running = true;
        assert_eq!(
            StackState::of(&view, Part::Web).toggle(),
            Some(StackToggle::Stop)
        );
        view.stopping = true;
        assert_eq!(StackState::of(&view, Part::Web), StackState::Stopping);
        assert_eq!(StackState::of(&view, Part::Web).toggle(), None);
        // The AI servers have a row of their own, whatever the web's says.
        view.servers = vec![DevServer {
            name: "ai".into(),
            ..DevServer::default()
        }];
        view.ai_running = true;
        assert_eq!(
            stack_rows(Some(&view)),
            [
                (Part::Web, StackState::Stopping),
                (Part::Ai, StackState::Running)
            ]
        );
        view.ai_paused = true;
        assert_eq!(stack_rows(Some(&view)).len(), 1);
        view.cli_found = false;
        assert!(stack_rows(Some(&view)).is_empty());
        assert!(stack_rows(None).is_empty());
    }
}
