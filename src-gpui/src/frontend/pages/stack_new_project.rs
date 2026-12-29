//! The Localhost page's New project button: a name box that opens in the
//! Projects card, then `haskone-dev new <name>`, which makes the folder in
//! the projects folder with a starter page (`haskone_core::new_project`).
//! The name is checked here as the command line checks it, so a mistyped
//! one is explained at once instead of after a round trip.

use super::*;
use crate::app_command::{AppCommand, RequestMeta};
use crate::frontend::widgets::{ButtonExt, ToastKind, Tone};
use gpui_kit::component::input::InputEvent;
use haskone_core::new_project::valid_name;

/// The new project's name box, open while the user types a name.
const NAME_BOX: &str = "stackNewProject";

impl Desktop {
    /// Opens the name box, empty and focused; Enter makes the project.
    pub(super) fn stack_new_project_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.form(NAME_BOX, "", window, cx);
        let Some(input) = self.overlay.forms.get(NAME_BOX).cloned() else {
            return;
        };
        input.update(cx, |state, cx| state.focus(window, cx));
        self.overlay.input_subscriptions.push(cx.subscribe_in(
            &input,
            window,
            |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.stack_new_project_create(window, cx);
                }
            },
        ));
        cx.notify();
    }

    /// Makes the project typed, or says why the name cannot be one.
    fn stack_new_project_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(input) = self.overlay.forms.get(NAME_BOX).cloned() else {
            return;
        };
        let name = input.read(cx).value().trim().to_owned();
        if !valid_name(&name) {
            self.notify_toast(ToastKind::Error, label("stack.newProjectInvalid"));
            cx.notify();
            return;
        }
        self.overlay.forms.remove(NAME_BOX);
        self.request(
            AppCommand::DevStackNewProject { name },
            None,
            RequestMeta::default(),
            window,
            cx,
        );
        cx.notify();
    }

    /// The Projects card's buttons: New project beside `open` (Open
    /// projects folder), or the name box with Create and Cancel while it
    /// is open. Dimmed until the stack is set up.
    pub(super) fn stack_new_project_controls(
        &self,
        open: AnyElement,
        set_up: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        if let Some(input) = self.overlay.forms.get(NAME_BOX) {
            let field = div()
                .w(px(200.))
                .child(self.text_field(
                    input,
                    widgets::input(input),
                    label("stack.newProjectHint").into(),
                    true,
                    window,
                    cx,
                ))
                .into_any_element();
            let create = self
                .btn(
                    "stack-new-project-create",
                    label("stack.newProjectCreate"),
                    Some("PlusIcon"),
                    Tone::Accent,
                )
                .on_click(
                    cx.listener(|this, _, window, cx| this.stack_new_project_create(window, cx)),
                )
                .into_any_element();
            let cancel = self
                .btn(
                    "stack-new-project-cancel",
                    label("common.cancel"),
                    Some("CloseIcon"),
                    Tone::Plain,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.overlay.forms.remove(NAME_BOX);
                    cx.notify();
                }))
                .into_any_element();
            return vec![field, create, cancel];
        }
        let new = self
            .btn(
                "stack-new-project",
                label("stack.newProject"),
                Some("PlusIcon"),
                Tone::Accent,
            )
            .inert_dimmed(!set_up)
            .on_click(cx.listener(|this, _, window, cx| this.stack_new_project_edit(window, cx)))
            .into_any_element();
        vec![new, open]
    }
}
