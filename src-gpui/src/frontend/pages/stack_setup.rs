//! The Localhost page's first run: before the stack has a folder, the Local
//! server card offers to set it up where `haskone_core::location`
//! suggests (`D:\haskone`, or beside a portable copy), in another folder,
//! or from a Laragon or XAMPP folder found on this machine. Set up installs
//! Apache, PHP and MariaDB in the background; the Problems and Versions
//! sections follow each install.

use super::*;
use crate::app_command::{AppCommand, RequestMeta};
use crate::commands::DevStackView;
use crate::dev_page::DevFound;
use crate::frontend::widgets::{ButtonExt, Tone};

impl Desktop {
    /// The card's text before the first setup: where it goes and what it
    /// installs.
    pub(super) fn stack_setup_note(&self, view: &DevStackView) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(format!("{}: {}", label("stack.stackFolder"), view.root))
            .child(label("stack.setup.desc"))
            .into_any_element()
    }

    /// Set up, Change…, and Use Laragon / Use XAMPP for each found.
    pub(super) fn stack_setup_controls(
        &self,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let ready = view.cli_found;
        let mut controls = vec![
            self.btn(
                "stack-setup",
                label("stack.setup.go"),
                Some("BoltIcon"),
                if ready { Tone::Accent } else { Tone::Plain },
            )
            .inert_dimmed(!ready)
            .on_click(cx.listener(|this, _, window, cx| {
                this.nav.stack_busy = true;
                this.request(
                    AppCommand::DevStackSetup { from: None },
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                )
            }))
            .into_any_element(),
            self.btn(
                "stack-setup-folder",
                label("stack.setup.change"),
                Some("FolderOpenIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.request(
                    AppCommand::DevStackPickRoot,
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                )
            }))
            .into_any_element(),
        ];
        for found in &view.found {
            let name = match found.kind.as_str() {
                "laragon" => "Laragon",
                "xampp" => "XAMPP",
                _ => continue,
            };
            let found = found.clone();
            controls.push(
                self.btn(
                    SharedString::from(format!("stack-setup-{}", found.kind)),
                    tr!("stack.setup.use", name = name),
                    Some("TransferIcon"),
                    Tone::Plain,
                )
                .inert_dimmed(!ready)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.stack_setup_from(found.clone(), name, window, cx)
                }))
                .into_any_element(),
            );
        }
        controls
    }

    /// Asks first: the stack runs that folder's servers and copies its
    /// databases; the folder itself is not changed.
    fn stack_setup_from(
        &mut self,
        found: DevFound,
        name: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ask(
            tr!("stack.setup.useTitle", name = name),
            tr!(
                "stack.setup.useDesc",
                name = name,
                folder = found.folder.clone()
            ),
            tr!("stack.setup.use", name = name),
            false,
            move |this, window, cx| {
                this.nav.stack_busy = true;
                this.request(
                    AppCommand::DevStackSetup {
                        from: Some(found.clone()),
                    },
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                )
            },
            window,
            cx,
        )
    }
}
