//! What the AI router's tabs on the Intelligence page share: what they
//! show (`RouterView`), the poll that reads the router while one of them is
//! open, sending a change and the note that stands in when it does not run.
//! The tabs are `ai_models`, `ai_keys`, `ai_usage` and `ai_chat`; the host
//! does the work (`commands::dev_ai_router`).

use super::*;
use crate::app_command::{AppCommand, PendingCommand, RequestMeta};
use crate::dev_page::{ModelKind, RouterChange, RouterLook, RouterProvider};
use crate::frontend::face::Face;
use crate::frontend::logos;
use gpui_kit::component::input::TextareaState;

/// What the tabs show.
pub(in crate::frontend) struct RouterView {
    /// The kind of models listed.
    pub kind: ModelKind,
    /// Which of them, by where they run or what they cost.
    pub pick: super::ai_models::ModelPick,
    /// The span of the usage, one of `ai_usage::RANGES`.
    pub range: &'static str,
    /// The model the chat asks; empty: the router picks.
    pub model: String,
    pub picker: super::ai_chat_models::ChatPicker,
    /// The message box, made when the chat first shows.
    pub chat_box: Option<Entity<TextareaState>>,
    pub chat_scroll: ScrollHandle,
    /// How much of the conversation was drawn, to follow it as it grows.
    pub chat_drawn: usize,
    /// hask's face, at the start of a chat and by an answer being written.
    pub face: Option<Entity<Face>>,
    /// Another beside its name among the agents.
    pub row_face: Option<Entity<Face>>,
    /// The chat polls faster while an answer is written.
    pub chat_polls: bool,
    /// Whether the saved chats show, once the user chose; else by the width.
    pub chats: Option<bool>,
    /// Counts what was typed in their search, to ask once it rests.
    pub finds: u64,
    /// The chat and the message in it to scroll to, once it is open.
    pub goes_to: Option<(u64, usize)>,
    pub pictures: super::ai_chat_files::Pictures,
}

impl Default for RouterView {
    fn default() -> Self {
        Self {
            kind: ModelKind::Chat,
            pick: super::ai_models::ModelPick::default(),
            range: "7d",
            model: String::new(),
            picker: super::ai_chat_models::ChatPicker::default(),
            chat_box: None,
            chat_scroll: ScrollHandle::new(),
            chat_drawn: 0,
            face: None,
            row_face: None,
            chat_polls: false,
            chats: None,
            finds: 0,
            goes_to: None,
            pictures: Default::default(),
        }
    }
}

impl Desktop {
    /// Asks for the router with the usage only while it shows: reading it
    /// goes through every request the router kept.
    pub(super) fn poll_ai_router(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let range = if self.desk("ai").tab == "usage" {
            self.nav.ai_router.range.to_owned()
        } else {
            String::new()
        };
        self.request(
            AppCommand::DevAiRouter { range },
            Some(Answer::DevAiRouter),
            RequestMeta::default(),
            window,
            cx,
        );
    }

    pub(super) fn ai_router_do(
        &mut self,
        change: RouterChange,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.request(
            AppCommand::DevAiRouterChange { change },
            None,
            RequestMeta::default(),
            window,
            cx,
        );
        cx.notify();
    }

    pub(super) fn ai_router_changing(&self) -> bool {
        self.pending
            .values()
            .any(|p| matches!(p.command, PendingCommand::Unit("dev_ai_router_change")))
    }

    pub(super) fn ai_look(&self) -> Option<&RouterLook> {
        self.held.ai_router.get()?.look.as_ref()
    }

    /// What stands in for a list of the router's that cannot be shown.
    pub(super) fn ai_router_missing(&self) -> String {
        let told = self.held.ai_router.get();
        // Before the first look the stack may already say it does not run.
        let runs = self.held.dev_stack.get().is_some_and(|v| {
            v.ai.as_ref()
                .is_none_or(|gateways| gateways.iter().any(|g| g.router))
        });
        if told.is_some_and(|r| r.failed) || !runs {
            tr!(
                "stack.ai.tab.usageOff",
                router = haskone_core::catalog::ai_router_name()
            )
        } else {
            label("stack.checking")
        }
    }

    /// A provider as people know it. The endpoints added by address all go
    /// by one id, and have names of their own.
    pub(super) fn ai_provider_name(&self, id: &str) -> String {
        if id == haskone_core::ai_router::CUSTOM {
            return label("stack.ai.keys.endpoint");
        }
        self.ai_look()
            .and_then(|look| look.providers.iter().find(|p| p.id == id))
            .map_or_else(|| id.to_owned(), |p| p.name.clone())
    }

    pub(super) fn ai_provider_icon(&self, provider: &RouterProvider) -> AnyElement {
        let logo = logos::for_ai(&provider.name).or_else(|| logos::for_ai(&provider.id));
        let other = if provider.search {
            "SearchIcon"
        } else {
            "GlobeIcon"
        };
        self.stack_logo(logo, other)
    }

    /// The Keys tab at a provider, to add a key for it.
    pub(super) fn ai_open_provider(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.clear_section_search("ai", window, cx);
        self.desk_open("ai", "keys", cx);
        self.desk_select("ai", Some(super::ai_keys::provider_key(id)));
        self.poll_page(window, cx);
        cx.notify();
    }
}
