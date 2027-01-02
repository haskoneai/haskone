//! Files in a chat with hask: chosen, dropped or pasted for the next
//! question, shown over the message box with where they go, and shown again
//! with the question they went with. The host reads and keeps them
//! (`commands::dev_ai_attach`).

use super::*;
use crate::dev_page::{DevAiFile, DevAiSaid, DevChatStep};
use crate::frontend::layout::anchor_probe;
use crate::frontend::widgets::{ButtonExt, Tone};
use crate::platform::file_picker::Pick;
use gpui_kit::component::input::Paste;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// The pictures drawn, by their data URL: each is decoded once.
#[derive(Default)]
pub(in crate::frontend) struct Pictures(RefCell<HashMap<String, Arc<Image>>>);

/// More than that are no longer on the page.
const MOST: usize = 200;

impl Pictures {
    fn of(&self, url: &str) -> Option<Arc<Image>> {
        use base64::Engine;
        let mut held = self.0.borrow_mut();
        if let Some(image) = held.get(url) {
            return Some(image.clone());
        }
        let data = url.strip_prefix("data:image/jpeg;base64,")?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(data)
            .ok()?;
        if held.len() >= MOST {
            held.clear();
        }
        let image = Arc::new(Image::from_bytes(ImageFormat::Jpeg, bytes));
        held.insert(url.to_owned(), image.clone());
        Some(image)
    }
}

impl Desktop {
    fn ai_chat_attached(&self) -> &[DevAiFile] {
        let told = self.held.ai_router.get();
        told.map_or(&[], |r| &r.chat.attached)
    }

    fn ai_chat_reading(&self) -> bool {
        self.held.ai_router.get().is_some_and(|r| r.chat.reading)
    }

    /// A picture is attached and the model chosen cannot see it: its name.
    fn ai_chat_blind(&self) -> Option<String> {
        let pictures = self
            .ai_chat_attached()
            .iter()
            .any(|f| !f.picture.is_empty());
        let model = self.ai_chat_model().filter(|o| !o.sees)?;
        pictures.then_some(model.name)
    }

    /// Whether there is a question to send; `blank`: nothing is typed.
    pub(super) fn ai_chat_sendable(&self, blank: bool) -> bool {
        let empty = blank && self.ai_chat_attached().is_empty();
        !empty && !self.ai_chat_reading() && self.ai_chat_blind().is_none()
    }

    /// Where the attached files go, and whether that is what holds them up.
    pub(super) fn ai_chat_files_note(&self) -> Option<(String, bool)> {
        if self.ai_chat_attached().is_empty() {
            return None;
        }
        if let Some(model) = self.ai_chat_blind() {
            return Some((tr!("stack.ai.talk.attach.blind", model = model), true));
        }
        let note = match self.ai_chat_model() {
            Some(o) if o.local && !o.cloud => "stack.ai.talk.attach.stays",
            Some(o) if o.volunteers => "stack.ai.talk.attach.volunteers",
            _ => "stack.ai.talk.attach.goes",
        };
        Some((label(note), false))
    }

    fn ai_chat_attach(&mut self, paths: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        if !paths.is_empty() {
            self.ai_chat_step(DevChatStep::Attach { paths }, window, cx);
        }
    }

    pub(super) fn ai_chat_dropped(
        &mut self,
        paths: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Else the window looks for the programs that hold the files.
        cx.stop_propagation();
        self.ai_chat_attach(paths.paths().to_vec(), window, cx);
    }

    /// Files or a picture on the clipboard go with the question.
    pub(super) fn ai_chat_paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = cx.read_from_clipboard() else {
            return;
        };
        let paths: Vec<PathBuf> = item
            .entries()
            .iter()
            .filter_map(|entry| match entry {
                ClipboardEntry::ExternalPaths(paths) => Some(paths.paths().to_vec()),
                _ => None,
            })
            .flatten()
            .collect();
        if !paths.is_empty() {
            cx.stop_propagation();
            self.ai_chat_attach(paths, window, cx);
            return;
        }
        // Word and the like add a picture of the text they copy.
        if item.text().is_some_and(|text| !text.is_empty()) {
            return;
        }
        let picture = item.into_entries().find_map(|entry| match entry {
            ClipboardEntry::Image(image) => Some(image.bytes),
            _ => None,
        });
        if let Some(picture) = picture {
            cx.stop_propagation();
            self.ai_chat_step(DevChatStep::Paste { picture }, window, cx);
        }
    }

    pub(super) fn ai_chat_attach_button(&self, ready: bool, cx: &mut Context<Self>) -> AnyElement {
        self.btn("ai-chat-attach", "", Some("AttachIcon"), Tone::Ghost)
            .accessibility_label(label("stack.ai.talk.attach.add"))
            .child(anchor_probe("ai-chat-attach", self.nav.anchors.clone()))
            .inert_dimmed(!ready)
            .on_click(cx.listener(|this, _, window, cx| {
                if this.options.fixture.is_some() {
                    return;
                }
                let dialog = rfd::FileDialog::new().set_title(label("stack.ai.talk.attach.add"));
                let Some(picker) =
                    this.start_picker(window, cx, "chat-attach", dialog, Pick::Files)
                else {
                    return;
                };
                cx.spawn_in(window, async move |this, cx| {
                    let paths = picker.choose_all().await;
                    let _ = this.update_in(cx, |this, window, cx| {
                        this.ai_chat_attach(paths, window, cx);
                    });
                })
                .detach();
            }))
            .into_any_element()
    }

    /// The files for the next question, each with a cross to take it away.
    pub(super) fn ai_chat_files(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.nav.palette;
        let files = self.ai_chat_attached();
        let reading = self.ai_chat_reading();
        if files.is_empty() && !reading {
            return None;
        }
        let chips = files.iter().enumerate().map(|(at, file)| {
            let remove = self
                .btn_small(
                    SharedString::from(format!("ai-chat-detach-{at}")),
                    "",
                    Some("DismissIcon"),
                    Tone::Ghost,
                )
                .accessibility_label(tr!("stack.ai.talk.attach.remove", name = file.name))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ai_chat_step(DevChatStep::Detach { at }, window, cx);
                }));
            let mark = match self.nav.ai_router.pictures.of(&file.picture) {
                Some(picture) => img(picture)
                    .w(px(32.))
                    .h(px(32.))
                    .rounded(px(4.))
                    .object_fit(ObjectFit::Cover)
                    .flex_shrink_0()
                    .into_any_element(),
                None => icon("DocumentIcon", p.muted)
                    .size(px(16.))
                    .into_any_element(),
            };
            self.ai_file_chip(mark, file.name.clone()).child(remove)
        });
        let wait = reading.then(|| {
            div()
                .text_color(p.muted)
                .child(label("stack.ai.talk.attach.reading"))
        });
        Some(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.))
                .children(chips)
                .children(wait)
                .into_any_element(),
        )
    }

    fn ai_file_chip(&self, mark: AnyElement, name: String) -> Div {
        let p = self.nav.palette;
        div()
            .h(px(40.))
            .max_w(px(260.))
            .pl(px(6.))
            .pr(px(4.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .child(mark)
            .child(div().min_w_0().truncate().child(name))
    }

    /// The files that went with a question, over its text.
    pub(super) fn ai_said_files(&self, said: &DevAiSaid) -> Option<AnyElement> {
        if said.files.is_empty() && said.pictures.is_empty() {
            return None;
        }
        let p = self.nav.palette;
        let pictures = said.pictures.iter().map(|url| {
            let frame = div()
                .w(px(160.))
                .h(px(120.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(10.))
                .border_1()
                .border_color(p.stroke)
                .bg(p.layer);
            match self.nav.ai_router.pictures.of(url) {
                Some(picture) => frame.child(
                    img(picture)
                        .w(px(158.))
                        .h(px(118.))
                        .rounded(px(9.))
                        .object_fit(ObjectFit::Cover),
                ),
                None => frame.child(icon("PictureIcon", p.faint).size(px(24.))),
            }
        });
        let files = said.files.iter().map(|name| {
            let mark = icon("DocumentIcon", p.muted)
                .size(px(16.))
                .into_any_element();
            self.ai_file_chip(mark, name.clone()).pr(px(12.))
        });
        Some(
            div()
                .max_w(relative(0.8))
                .flex()
                .flex_wrap()
                .justify_end()
                .gap(px(6.))
                .children(pictures)
                .children(files)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Pictures;

    #[test]
    fn a_picture_is_decoded_once_and_nothing_else_is_one() {
        let pictures = Pictures::default();
        let url = "data:image/jpeg;base64,/9j/";
        let first = pictures.of(url).unwrap();
        assert!(std::sync::Arc::ptr_eq(&first, &pictures.of(url).unwrap()));
        assert!(pictures.of("").is_none() && pictures.of("https://hask.one/a.jpg").is_none());
    }
}
