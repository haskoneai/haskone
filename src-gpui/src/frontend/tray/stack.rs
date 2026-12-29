//! The local server in the tray's quick panel: a row with its state that
//! opens the Localhost page, and Start or Stop beside it. While the panel
//! shows, the desktop asks for the server's state with each sample
//! (`poll_tray_stack`); the Localhost page asks for itself. Without
//! `haskone-dev.exe` beside the app there is nothing to start, so no row.
use super::*;
use crate::app_command::{AppCommand, RequestMeta};
use crate::commands::DevStackView;

/// What the local server is doing, as the page's state pill says it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::frontend) enum StackState {
    #[default]
    Stopped,
    Starting,
    Running,
    Stopping,
}

impl StackState {
    pub(in crate::frontend) fn of(view: &DevStackView) -> Self {
        if view.stopping {
            Self::Stopping
        } else if view.starting {
            Self::Starting
        } else if view.running {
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

/// The panel's row for the server, when it has one.
pub(super) fn stack_row(view: Option<&DevStackView>) -> Option<StackState> {
    view.filter(|view| view.cli_found).map(StackState::of)
}

impl Desktop {
    /// While the quick panel shows, and the Localhost page is not the one
    /// asking, asks for the server's state.
    pub(in crate::frontend) fn poll_tray_stack(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.nav.page == Page::Stack {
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
        toggle: StackToggle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.nav.stack_busy = true;
        let command = match toggle {
            StackToggle::Start => AppCommand::DevStackStart,
            StackToggle::Stop => AppCommand::DevStackStop,
        };
        self.request(command, None, RequestMeta::default(), window, cx);
    }
}

impl Flyout {
    /// The server's row: its icon, name and state, a click away from the
    /// Localhost page, then Start or Stop.
    pub(super) fn stack_row(&self, state: StackState, p: Palette, cx: &mut Context<Self>) -> Div {
        let name = label("stack.title");
        let status = label(&format!("stack.state.{}", state.key()));
        let dot = match state {
            // The page's state pill uses the network colour for "ok".
            StackState::Running => p.network,
            StackState::Stopped => p.faint,
            StackState::Starting | StackState::Stopping => p.accent,
        };
        let open = self
            .pressable(
                "tray-localhost",
                tr!("tray.openPage", page = label("shell.page.stack")),
                Ask::Localhost,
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
            .child(icon("ServerIcon", p.muted).size(px(16.)).flex_shrink_0())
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
                "tray-stack-toggle",
                text.clone(),
                Ask::Stack(toggle),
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
    use super::{StackState, StackToggle, stack_row};
    use crate::commands::DevStackView;

    #[test]
    fn the_panel_offers_start_or_stop_only_when_the_server_is_at_rest() {
        let mut view = DevStackView {
            cli_found: true,
            ..DevStackView::default()
        };
        assert_eq!(stack_row(Some(&view)), Some(StackState::Stopped));
        assert_eq!(StackState::Stopped.toggle(), Some(StackToggle::Start));
        view.running = true;
        assert_eq!(StackState::of(&view).toggle(), Some(StackToggle::Stop));
        view.stopping = true;
        assert_eq!(StackState::of(&view), StackState::Stopping);
        assert_eq!(StackState::of(&view).toggle(), None);
        view.cli_found = false;
        assert_eq!(stack_row(Some(&view)), None);
        assert_eq!(stack_row(None), None);
    }
}
