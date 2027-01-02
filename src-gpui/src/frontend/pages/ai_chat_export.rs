//! The ⋯ menu of hask's page: saves the chat shown, or all of them, as a
//! file, and brings chats in from one (`commands::dev_ai_files`).

use super::*;
use crate::app_command::{AppCommand, PendingCommand, RequestMeta};
use crate::dev_page::DevChatFile;
use crate::frontend::layout::{Side, anchor_probe};
use crate::frontend::widgets::Tone;
use crate::platform::file_picker::Pick;
use haskone_core::chat_files::{Form, file_name};

/// An item of the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::frontend) enum ChatFiles {
    /// The chat shown, or all.
    Export {
        all: bool,
        form: Form,
    },
    Import,
}

const MENU: &str = "ai-chat-more";

impl Desktop {
    pub(super) fn ai_chat_more(&self, cx: &mut Context<Self>) -> AnyElement {
        let told = self.held.ai_router.get();
        let none = told.is_none_or(|r| r.chats.is_empty());
        // One under way is saved once its answer is complete.
        let unsaved = told.is_none_or(|r| r.chat.id.is_none() || r.chat.running);
        let busy = self
            .pending
            .values()
            .any(|p| matches!(p.command, PendingCommand::Unit("dev_ai_chat_file")));
        let item = |key: &str, all, form, off| {
            MenuItem::new(
                label(&format!("stack.ai.talk.files.{key}")),
                FrontendAction::ChatFiles(ChatFiles::Export { all, form }),
            )
            .icon("DownloadIcon")
            .disabled(off || busy)
        };
        let items = vec![
            item("markdown", false, Form::Markdown, unsaved),
            item("json", false, Form::Json, unsaved),
            MenuItem::separator(),
            item("allMarkdown", true, Form::Markdown, none),
            item("allJson", true, Form::Json, none),
            MenuItem::separator(),
            MenuItem::new(
                label("stack.ai.talk.files.import"),
                FrontendAction::ChatFiles(ChatFiles::Import),
            )
            .icon("UploadIcon")
            .disabled(busy),
        ];
        self.btn(MENU, "", Some("MoreIcon"), Tone::Plain)
            .accessibility_label(label("stack.ai.talk.files.menu"))
            .child(anchor_probe(MENU, self.nav.anchors.clone()))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_anchored(items.clone(), MENU, Side::Below, window, cx);
            }))
            .into_any_element()
    }

    pub(in crate::frontend) fn ai_chat_file(
        &mut self,
        chosen: ChatFiles,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.options.fixture.is_some() {
            return;
        }
        let (kind, dialog, pick, export) = match chosen {
            ChatFiles::Export { all, form } => {
                let Some(told) = self.held.ai_router.get() else {
                    return;
                };
                let id = told.chat.id.filter(|_| !all);
                if id.is_none() && !all {
                    return;
                }
                let title = told.chats.iter().find(|c| Some(c.id) == id);
                let now = time::OffsetDateTime::now_local()
                    .unwrap_or_else(|_| time::OffsetDateTime::now_utc());
                let name = file_name(
                    title.map(|c| c.title.as_str()),
                    &now.date().to_string(),
                    form,
                );
                let filter = match form {
                    Form::Json => "JSON",
                    Form::Markdown => "Markdown",
                };
                let dialog = rfd::FileDialog::new()
                    .add_filter(filter, &[form.ending()])
                    .set_file_name(name);
                ("chat-export", dialog, Pick::Save, Some((id, form)))
            }
            ChatFiles::Import => {
                let dialog = rfd::FileDialog::new()
                    .add_filter(label("stack.ai.talk.files.filter"), &["json", "zip"]);
                ("chat-import", dialog, Pick::File, None)
            }
        };
        let Some(picker) = self.start_picker(window, cx, kind, dialog, pick) else {
            return;
        };
        cx.spawn_in(window, async move |this, cx| {
            let Some(path) = picker.choose().await else {
                return;
            };
            let file = match export {
                Some((id, form)) => DevChatFile::Export { id, form, path },
                None => DevChatFile::Import { path },
            };
            let _ = this.update_in(cx, |this, window, cx| {
                this.request(
                    AppCommand::DevAiChatFile { file },
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                );
                cx.notify();
            });
        })
        .detach();
    }
}
