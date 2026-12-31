//! hask, the chat, on a page of its own (`Page::Chat`): a conversation with a model
//! through the AI router, the one it picks or one the user chose
//! (`ai_chat_models`), beside the saved ones, which the dashboard shows too.
//! The host saves the conversation and writes the answer into it as it
//! arrives (`commands::dev_ai_chat`), so the page polls faster meanwhile.

use super::*;
use crate::app_command::{AppCommand, RequestMeta};
use crate::dev_page::{DevAiSaid, DevChatStep};
use crate::frontend::face::Face;
use crate::frontend::layout::anchor_probe;
use crate::frontend::widgets::{ButtonExt, Tone};
use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use haskone_core::model_names;

/// The message box grows with its text up to this many lines.
const LINES: usize = 8;
/// What an empty chat offers to start with (`stack.ai.talk.try`).
const STARTS: [(&str, &str); 4] = [
    ("error", "DiagnoseIcon"),
    ("code", "CodeIcon"),
    ("query", "StorageIcon"),
    ("text", "DocumentIcon"),
];
/// How often an answer under way is read.
const WRITING: std::time::Duration = std::time::Duration::from_millis(250);
/// The width of the conversation's column.
const COLUMN: f32 = 820.;
/// The width of the saved chats, and of a window that shows them unasked.
const CHATS: f32 = 230.;
const CHATS_FROM: f32 = 960.;

impl Desktop {
    /// The box, made when the tab first shows; Enter sends, Shift+Enter
    /// starts a line.
    fn ai_chat_box(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextareaState> {
        if let Some(input) = &self.nav.ai_router.chat_box {
            return input.clone();
        }
        let input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, LINES)
                .submit_on_enter(true)
        });
        cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { shift: false, .. } => this.ai_chat_send(window, cx),
            // The button follows whether there is something to send, the
            // frame whether the box has the keyboard.
            InputEvent::Change | InputEvent::Focus | InputEvent::Blur => cx.notify(),
            _ => {}
        })
        .detach();
        self.nav.ai_router.chat_box = Some(input.clone());
        input
    }

    fn ai_chat_step(&mut self, step: DevChatStep, window: &mut Window, cx: &mut Context<Self>) {
        self.request(
            AppCommand::DevAiChat { step },
            None,
            RequestMeta::default(),
            window,
            cx,
        );
        cx.notify();
    }

    fn ai_chat_send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(input) = self.nav.ai_router.chat_box.clone() else {
            return;
        };
        let text = input.read(cx).value().trim().to_owned();
        let ready = self
            .held
            .ai_router
            .get()
            .is_some_and(|r| r.look.is_some() && !r.chat.running);
        if text.is_empty() || !ready {
            return;
        }
        input.update(cx, |state, cx| state.set_value("", window, cx));
        let model = self.ai_chat_asked();
        self.ai_chat_step(DevChatStep::Send { model, text }, window, cx);
    }

    /// The model a question goes to; empty: the router picks.
    fn ai_chat_asked(&self) -> String {
        self.ai_chat_model().map(|o| o.model).unwrap_or_default()
    }

    /// Reads the conversation often until its answer is complete.
    fn ai_chat_follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chat = self.held.ai_router.get().map(|r| &r.chat);
        let running = chat.is_some_and(|c| c.running);
        let drawn = chat.map_or(0, |c| c.said.iter().map(|s| s.text.len() + 1).sum());
        if self.nav.ai_router.chat_drawn != drawn {
            self.nav.ai_router.chat_drawn = drawn;
            self.nav.ai_router.chat_scroll.scroll_to_bottom();
        }
        if !running || self.nav.ai_router.chat_polls || self.options.fixture.is_some() {
            return;
        }
        self.nav.ai_router.chat_polls = true;
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(WRITING).await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.nav.ai_router.chat_polls = false;
                if this.nav.page == Page::Chat {
                    this.poll_ai_router(window, cx);
                    // The next look follows even when nothing new came.
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// The page: its buttons over the conversation.
    pub(in crate::frontend) fn chat_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let page = self.ai_chat_page(window, cx);
        let shown = self.ai_chats_shown(window);
        let list = shown.then(|| self.ai_chats(cx));
        let body = div()
            .size_full()
            .min_h_0()
            .flex()
            .children(list)
            .child(div().flex_1().min_w_0().h_full().child(page))
            .into_any_element();
        let actions = self.ai_chat_actions(shown, cx);
        self.desk_frame("chat", Vec::new(), actions, body, cx)
    }

    fn ai_chats_shown(&self, window: &Window) -> bool {
        let any = self
            .held
            .ai_router
            .get()
            .is_some_and(|r| r.look.is_some() && !r.chats.is_empty());
        let wide = f32::from(window.viewport_size().width) >= CHATS_FROM;
        any && self.nav.ai_router.chats.unwrap_or(wide)
    }

    /// The saved chats: a click opens one, the bin deletes it.
    fn ai_chats(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.nav.palette;
        let told = self.held.ai_router.get();
        let open = told.and_then(|r| r.chat.id);
        let chats = told.map_or(&[][..], |r| &r.chats);
        let rows = chats.iter().map(|chat| {
            let id = chat.id;
            let on = open == Some(id);
            let name = if chat.title.is_empty() {
                label("stack.ai.talk.clear")
            } else {
                chat.title.clone()
            };
            let anchor = SharedString::from(format!("ai-chats-{id}"));
            let asked = name.clone();
            let row = gpui_kit::base::Button::new(anchor.clone())
                .relative()
                .flex_1()
                .min_w_0()
                .px(px(10.))
                .py(px(6.))
                .justify_start()
                .rounded(px(6.))
                .line_height(theme::line_height())
                .when(!on, |b| b.hover(move |s| s.bg(p.hover)))
                .accessibility_label(name.clone())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .min_w_0()
                        .child(div().max_w_full().truncate().child(name))
                        .child(
                            div()
                                .text_size(theme::font(11.))
                                .text_color(p.muted)
                                .child(super::settings::short_time(chat.updated)),
                        ),
                )
                .child(anchor_probe(anchor, self.nav.anchors.clone()))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if !on {
                        this.ai_chat_step(DevChatStep::Open { id }, window, cx);
                    }
                }));
            let remove = self
                .btn_small(
                    SharedString::from(format!("ai-chats-remove-{id}")),
                    "",
                    Some("TrashIcon"),
                    Tone::Ghost,
                )
                .accessibility_label(tr!("stack.ai.talk.remove", name = asked.clone()))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ask(
                        label("stack.ai.talk.removeTitle"),
                        tr!("stack.ai.talk.removeAsk", name = asked.clone()),
                        label("common.delete"),
                        true,
                        move |this, window, cx| {
                            this.ai_chat_step(DevChatStep::Remove { id }, window, cx)
                        },
                        window,
                        cx,
                    )
                }));
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .pr(px(4.))
                .rounded(px(6.))
                .when(on, |d| d.bg(p.accent.opacity(0.14)))
                .child(row)
                .child(remove)
        });
        div()
            .id("ai-chats")
            .w(px(CHATS))
            .flex_shrink_0()
            .h_full()
            .overflow_y_scroll()
            .pl(px(12.))
            .pr(px(8.))
            .pb(px(10.))
            .border_r_1()
            .border_color(p.stroke)
            .flex()
            .flex_col()
            .gap(px(2.))
            .children(rows)
            .into_any_element()
    }

    /// Opens the page, from wherever a link to it is.
    pub(super) fn chat_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.act(FrontendAction::Page(Page::Chat), window, cx);
        cx.notify();
    }

    /// Over the conversation: the saved ones, and a new one.
    fn ai_chat_actions(&self, shown: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let told = self.held.ai_router.get();
        let mut actions = Vec::new();
        if told.is_some_and(|r| r.look.is_some() && !r.chats.is_empty()) {
            actions.push(
                self.btn(
                    "ai-chats-toggle",
                    label("stack.ai.talk.chats"),
                    Some("HistoryIcon"),
                    Tone::Plain,
                )
                .child(anchor_probe("ai-chats-toggle", self.nav.anchors.clone()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.nav.ai_router.chats = Some(!shown);
                    cx.notify();
                }))
                .into_any_element(),
            );
        }
        if told.is_none_or(|r| r.chat.said.is_empty()) {
            return actions;
        }
        actions.push(
            self.btn(
                "ai-chat-clear",
                label("stack.ai.talk.clear"),
                Some("PlusIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.ai_chat_step(DevChatStep::Clear, window, cx);
                if let Some(input) = this.nav.ai_router.chat_box.clone() {
                    input.update(cx, |state, cx| state.focus(window, cx));
                }
            }))
            .into_any_element(),
        );
        actions
    }

    fn ai_chat_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let input = self.ai_chat_box(window, cx);
        self.ai_chat_follow(window, cx);
        let face = self.ai_chat_face(cx);
        let p = self.nav.palette;
        let told = self.held.ai_router.get();
        let ready = told.is_some_and(|r| r.look.is_some());
        let running = told.is_some_and(|r| r.chat.running);
        let said: &[DevAiSaid] = told.map_or(&[], |r| &r.chat.said);
        let body = if said.is_empty() {
            self.ai_chat_start(ready, face, cx)
        } else {
            let last = said.len() - 1;
            let messages: Vec<AnyElement> = said
                .iter()
                .enumerate()
                .map(|(at, s)| {
                    let writing = (running && at == last).then(|| face.clone());
                    self.ai_said(at, s, at == last, writing, cx)
                })
                .collect();
            let scroll = self.nav.ai_router.chat_scroll.clone();
            div()
                .size_full()
                .relative()
                .child(
                    div()
                        .id("ai-chat-said")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&scroll)
                        .child(
                            div()
                                .w_full()
                                .max_w(px(COLUMN))
                                .mx_auto()
                                .flex()
                                .flex_col()
                                .gap(px(20.))
                                .px(px(14.))
                                .pt(px(8.))
                                .pb(px(24.))
                                .children(messages),
                        ),
                )
                .child(scrollbar::scrollbar("ai-chat-scrollbar", &scroll, p.dark))
                .into_any_element()
        };
        let composer = self.ai_chat_composer(&input, ready, running, window, cx);
        let unsaved = self.held.ai_router.get().is_some_and(|r| r.chat.unsaved);
        let note = if unsaved {
            label("stack.ai.talk.unsaved")
        } else if self.ai_chat_model().is_some_and(|o| o.volunteers) {
            label("stack.ai.routed.volunteersNote")
        } else {
            label("stack.ai.talk.note")
        };
        div()
            .size_full()
            .min_h_0()
            .px(px(12.))
            .pb(px(10.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(div().flex_1().min_h_0().child(body))
            .child(
                div()
                    .w_full()
                    .max_w(px(COLUMN))
                    .mx_auto()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(composer)
                    .child(
                        div()
                            .text_center()
                            .text_size(theme::font(12.))
                            .text_color(p.muted)
                            .child(note),
                    ),
            )
            .into_any_element()
    }

    /// The message box: the text, and under it the model asked and Send.
    fn ai_chat_composer(
        &self,
        input: &Entity<TextareaState>,
        ready: bool,
        running: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let (empty, blank, focused) = {
            let state = input.read(cx);
            let text = state.value();
            (
                text.is_empty(),
                text.trim().is_empty(),
                state.focus_handle(cx).is_focused(window),
            )
        };
        let hint = SharedString::from(label("stack.ai.talk.hint"));
        let send = if running {
            self.btn(
                "ai-chat-stop",
                label("stack.ai.talk.stop"),
                Some("StopIcon"),
                Tone::Plain,
            )
            .on_click(
                cx.listener(|this, _, window, cx| this.ai_chat_step(DevChatStep::Stop, window, cx)),
            )
        } else {
            self.btn(
                "ai-chat-send",
                label("stack.ai.talk.send"),
                Some("ChannelIcon"),
                Tone::Accent,
            )
            .inert_dimmed(blank || !ready)
            .on_click(cx.listener(|this, _, window, cx| this.ai_chat_send(window, cx)))
        };
        let list = self.ai_picker_list(window, cx);
        let button = self.ai_picker_button(ready, cx);
        let target = input.clone();
        div()
            .relative()
            .child(
                div()
                    .id("ai-chat-composer")
                    .rounded(px(12.))
                    .border_1()
                    .border_color(if focused {
                        p.accent.opacity(0.7)
                    } else {
                        p.stroke_strong
                    })
                    .bg(p.control_face)
                    .p(px(8.))
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    // Anywhere in the frame is the box.
                    .on_click(move |_, window, cx| {
                        target.update(cx, |state, cx| state.focus(window, cx));
                    })
                    .child(
                        div()
                            .relative()
                            .when(empty, |d| {
                                d.child(
                                    div()
                                        .absolute()
                                        // Where the text area puts its own first line.
                                        .top(px(8.))
                                        .left(px(10.))
                                        .text_color(p.faint)
                                        .line_height(rems(1.25))
                                        .child(Text::new_inaccessible(hint.clone())),
                                )
                            })
                            .child(
                                Textarea::new(input)
                                    .appearance(false)
                                    .px_0()
                                    .py_0()
                                    .text_size(theme::font(14.))
                                    .disabled(!ready)
                                    .aria_label(hint),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(button)
                            .child(div().flex_1())
                            .child(send),
                    ),
            )
            .children(list)
            .into_any_element()
    }

    /// hask's face; still in tests.
    fn ai_chat_face(&mut self, cx: &mut Context<Self>) -> Entity<Face> {
        let told = self.held.ai_router.get();
        let started = told.is_some_and(|r| !r.chat.said.is_empty());
        let busy = told.is_some_and(|r| r.chat.running);
        let still = self.options.fixture.is_some();
        let face = self
            .nav
            .ai_router
            .face
            .get_or_insert_with(|| cx.new(|_| Face::new(still)))
            .clone();
        face.update(cx, |face, _| {
            face.show(if started { 22. } else { 80. }, busy);
        });
        face
    }

    /// An empty chat: what to ask, and a few ways to begin; or Start, while
    /// nothing runs that could answer.
    fn ai_chat_start(&self, ready: bool, face: Entity<Face>, cx: &mut Context<Self>) -> AnyElement {
        let p = self.nav.palette;
        // Who picks the model is worth saying only while nobody has.
        let lead = match (ready, self.ai_chat_model()) {
            (false, _) => Some(self.ai_router_missing()),
            (true, Some(_)) => None,
            (true, None) => Some(tr!(
                "stack.ai.talk.lead",
                router = haskone_core::catalog::ai_router_name()
            )),
        };
        let view = self.held.dev_stack.get();
        let power = (!ready && view.is_some_and(|v| !v.ai_running && !v.ai_starting))
            .then(|| self.ai_power(view, Tone::Danger, cx))
            .flatten();
        let starts = STARTS.into_iter().map(|(key, glyph)| {
            let id = SharedString::from(format!("ai-chat-try-{key}"));
            let begin = label(&format!("stack.ai.talk.try.{key}.text"));
            gpui_kit::base::Button::new(id.clone())
                .relative()
                .w(px(250.))
                .px(px(14.))
                .py(px(12.))
                .gap(px(10.))
                .justify_start()
                .rounded(px(10.))
                .border_1()
                .border_color(p.stroke)
                .bg(p.layer)
                .line_height(theme::line_height())
                .hover(move |s| s.bg(p.hover))
                .accessibility_label(label(&format!("stack.ai.talk.try.{key}.name")))
                .child(icon(glyph, p.accent).size(px(18.)))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .child(label(&format!("stack.ai.talk.try.{key}.name"))),
                )
                .child(anchor_probe(id, self.nav.anchors.clone()))
                .on_click(cx.listener(move |this, _, window, cx| {
                    // Only the beginning: the rest is the user's to write.
                    if let Some(input) = this.nav.ai_router.chat_box.clone() {
                        input.update(cx, |state, cx| {
                            state.set_value("", window, cx);
                            state.insert(begin.clone(), window, cx);
                            state.focus(window, cx);
                        });
                    }
                    cx.notify();
                }))
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .child(face)
            .child(
                div()
                    .mt(px(6.))
                    .text_size(theme::font(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(label("stack.ai.talk.title")),
            )
            .children(lead.map(|lead| {
                div()
                    .max_w(px(520.))
                    .text_center()
                    .text_color(p.muted)
                    .child(lead)
            }))
            .children(power.map(|button| div().mt(px(10.)).child(button)))
            .when(ready, |d| {
                d.child(
                    div()
                        .mt(px(14.))
                        .max_w(px(512.))
                        .flex()
                        .flex_wrap()
                        .justify_center()
                        .gap(px(10.))
                        .children(starts),
                )
            })
            .into_any_element()
    }

    fn ai_said(
        &self,
        at: usize,
        said: &DevAiSaid,
        last: bool,
        // The face, while this answer is written.
        face: Option<Entity<Face>>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let writing = face.is_some();
        if said.user {
            return div()
                .flex()
                .justify_end()
                .child(
                    div()
                        .max_w(relative(0.8))
                        .px(px(14.))
                        .py(px(9.))
                        .rounded(px(10.))
                        .bg(p.accent.opacity(0.16))
                        .child(said.text.clone()),
                )
                .into_any_element();
        }
        let known = model_names::friendly(&said.model);
        let name = (!said.model.is_empty()).then_some(known.title);
        let text = said.text.clone();
        let copy = (!writing && !text.is_empty()).then(|| {
            self.btn_small(
                SharedString::from(format!("ai-chat-copy-{at}")),
                label("common.edit.copy"),
                Some("CopyIcon"),
                Tone::Ghost,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.copy_text(text.clone(), label("stack.ai.talk.answer"), cx);
                cx.notify();
            }))
        });
        let again = (last && !writing).then(|| {
            self.btn_small(
                "ai-chat-again",
                label("stack.ai.talk.again"),
                Some("RefreshIcon"),
                Tone::Ghost,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                let model = this.ai_chat_asked();
                this.ai_chat_step(DevChatStep::Retry { model }, window, cx);
            }))
        });
        let tools = copy.is_some() || again.is_some();
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .text_size(theme::font(12.))
                    .text_color(p.muted)
                    .child(match face {
                        Some(face) => face.into_any_element(),
                        None => self.stack_logo(known.logo, "ChipIcon").into_any_element(),
                    })
                    .children(name),
            )
            .child(gpui_kit::component::text::TextView::markdown(
                SharedString::from(format!("ai-chat-text-{at}")),
                SharedString::from(said.text.clone()),
            ))
            .when(!said.error.is_empty(), |d| {
                d.child(self.desk_note(said.error.clone(), true))
            })
            .when(tools, |d| {
                d.child(
                    div()
                        .ml(px(-8.))
                        .flex()
                        .gap(px(4.))
                        .children(copy)
                        .children(again),
                )
            })
            .into_any_element()
    }
}
