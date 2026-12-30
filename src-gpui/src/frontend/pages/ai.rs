//! The Intelligence page (`Page::Ai`): everything AI on this computer in
//! one place, in the frame it shares with Localhost (`desk`). Overview (the
//! figures and the AI programs that run), Activity (`ai_activity`) and
//! Tools (the router and the AI tools installed, `ai_tools`) are tables.
//! So are Models (the router's, `ai_models`, and those on this computer,
//! `ai_local`) and the router's own tabs, Keys and Usage; the chat, which
//! asks a model through it, is a page of its own (`ai_chat`). System insights, what connected apps may read of this
//! computer (`ai_access`), is cards. The AI servers start and stop here,
//! apart from the web server, and one button pauses all of it.

use super::ai_load::Sampled;
use super::desk::DeskTab;
use super::section_rail::{RailEntry, RailSection};
use super::*;
use crate::app_command::{AppCommand, PendingCommand, RequestMeta};
use crate::commands::DevStackView;
use crate::frontend::widgets::{ButtonExt, Tone};
use haskone_core::ai_programs;

/// The page's tabs, each with its icon.
const TABS: [(&str, &str); 6] = [
    ("overview", "GaugeIcon"),
    ("models", "LayersIcon"),
    ("usage", "UsageIcon"),
    ("activity", "PulseIcon"),
    ("tools", "RobotIcon"),
    ("access", "ComputerIcon"),
];

/// The tabs that show the AI router.
const ROUTER_TABS: [&str; 3] = ["models", "keys", "usage"];

/// The router's own tabs, shown with Labs on (`page_tabs::LABS`). A link
/// to one of them still opens it, and its tab stays while it is open.
const LABS_TABS: [&str; 1] = ["usage"];

/// The tab in the strip that `tab` belongs to: the keys, which reach the
/// models, are a choice in the Models tab (`ai_model_pick`).
pub(super) fn strip_tab(tab: &str) -> &str {
    if tab == "keys" { "models" } else { tab }
}

impl Desktop {
    /// The page asks for the stack (its AI servers and tools), the activity
    /// and the state of AI access on each poll; the host answers the slow
    /// parts from its last look.
    pub(in crate::frontend) fn poll_ai(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for (command, answer) in [
            (AppCommand::DevStack { diagnose: false }, Answer::DevStack),
            (AppCommand::DevAiActivity, Answer::DevAiActivity),
            (AppCommand::AiAccessStatus, Answer::AiAccess),
        ] {
            self.request(command, Some(answer), RequestMeta::default(), window, cx);
        }
        if self.nav.page == Page::Chat || ROUTER_TABS.contains(&self.desk("ai").tab) {
            self.poll_ai_router(window, cx);
        }
    }

    /// Opens the page at what connected apps may read, its last tab.
    pub(in crate::frontend) fn open_ai_access(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.clear_section_search("ai", window, cx);
        self.desk_open("ai", "access", cx);
        if self.nav.page != Page::Ai {
            self.act(FrontendAction::Page(Page::Ai), window, cx);
        }
        cx.notify();
    }

    /// With each snapshot, and when the server list arrives, while the page
    /// shows: the AI programs' figures from the snapshot. The stack's own
    /// AI servers run in shared runtimes and are known by their process ids.
    pub(in crate::frontend) fn ai_sample(&mut self) {
        // The Welcome page counts the AI programs that run too.
        if !matches!(self.nav.page, Page::Ai | Page::Welcome) {
            return;
        }
        let Some(snapshot) = self.snapshot.as_ref() else {
            return;
        };
        let servers: Vec<(u32, ai_programs::Known)> = self
            .held
            .dev_stack
            .get()
            .iter()
            .flat_map(|view| &view.servers)
            .filter_map(|server| Some((server.pid?, ai_programs::stack_ai(&server.name)?)))
            .collect();
        let sampled: Vec<Sampled> = snapshot
            .processes
            .iter()
            .map(|p| Sampled {
                process: ai_programs::Process {
                    pid: p.pid,
                    ppid: p.ppid,
                    born: p.create_time.0,
                    known: servers
                        .iter()
                        .find(|(pid, _)| *pid == p.pid)
                        .map(|(_, known)| *known)
                        .or_else(|| {
                            ai_programs::identify(
                                &p.name,
                                p.path.as_deref(),
                                p.facts.command_line.as_deref(),
                            )
                        }),
                },
                cpu: f64::from(p.cpu),
                gpu: f64::from(p.gpu),
                memory: p.private_ws,
            })
            .collect();
        let (seq, at) = (snapshot.seq, snapshot.timestamp as f64);
        let every = self.interval as f64;
        self.nav.ai_load.sample(&sampled, seq, at, every);
    }

    pub(in crate::frontend) fn ai_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let view = self.held.dev_stack.get().cloned();
        let current = self.desk("ai").tab;
        let labs = self.labs_on();
        let tabs = TABS
            .into_iter()
            .filter(|(key, _)| labs || *key == current || !LABS_TABS.contains(key))
            .map(|(key, icon)| DeskTab {
                key,
                name: label(&format!("stack.ai.tab.{key}")),
                icon,
                dot: false,
            })
            .collect();
        // The tab's own buttons, then Start or Stop, then the one that
        // pauses all of it.
        let mut actions = match (&view, current) {
            (Some(view), "overview" | "tools") => self.ai_router_actions(view, cx),
            (Some(view), "models") if self.ai_shows_local() => self.ai_local_actions(view, cx),
            (_, "keys") => self.ai_keys_actions(cx),
            _ => Vec::new(),
        };
        actions.extend(self.ai_power(view.as_ref(), Tone::Danger, cx));
        actions.extend(self.ai_actions(view.as_ref(), cx));
        let body = match current {
            "activity" => self.ai_activity_table(window, cx),
            "tools" => self.ai_tools_table(window, cx),
            "access" => self.ai_access_page(window, cx),
            "models" => self.ai_models_table(window, cx),
            "keys" => self.ai_keys_table(window, cx),
            "usage" => self.ai_usage_table(window, cx),
            _ => {
                let status = self.ai_status(view.as_ref());
                self.ai_overview(status, window, cx)
            }
        };
        self.desk_frame("ai", tabs, actions, body, cx)
    }

    /// System insights: its switch, state and setup, as cards.
    fn ai_access_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let mut cards = Vec::new();
        self.ai_access_cards(&mut cards, window, cx);
        let section = RailSection {
            entry: RailEntry {
                key: "access",
                name: String::new(),
                icon: "ComputerIcon",
                dot: None,
            },
            cards,
            overlays: Vec::new(),
        };
        self.section_page(
            "ai",
            |this| &mut this.nav.ai_rail,
            vec![section],
            window,
            cx,
        )
    }

    /// How AI stands, over the Overview.
    fn ai_status(&self, view: Option<&DevStackView>) -> AnyElement {
        if view.is_some_and(|v| v.ai_paused) {
            let router = haskone_core::catalog::ai_router_name();
            let note = tr!("stack.ai.tab.pausedNote", router = router);
            return self.desk_status(label("stack.ai.tab.statusPaused"), "off", note);
        }
        let router = view.and_then(|v| v.ai.iter().flatten().find(|g| g.router));
        if view.is_some_and(|v| v.ai_stopping) {
            return self.desk_status(label("stack.state.stopping"), "busy", String::new());
        }
        if router.is_none() && view.is_some_and(|v| v.ai_starting || v.ai_running) {
            return self.desk_status(label("stack.state.starting"), "busy", String::new());
        }
        if view.is_some_and(|v| v.ai_failed) {
            let router = haskone_core::catalog::ai_router_name();
            let note = tr!("stack.ai.startFailed", router = router);
            return self.desk_status(label("stack.state.failed"), "warn", note);
        }
        if router.is_none() && !self.held.settings.ai_access {
            return self.desk_status(label("stack.ai.tab.statusOff"), "off", String::new());
        }
        let note = router.map(|g| g.api.clone()).unwrap_or_default();
        self.desk_status(label("stack.ai.tab.statusOn"), "ok", note)
    }

    /// Start or Stop for the AI servers, whichever their state calls for;
    /// neither while they are paused, when Resume is the way back, nor
    /// without any installed. `stop` is the tone of Stop.
    pub(super) fn ai_power(
        &self,
        view: Option<&DevStackView>,
        stop: Tone,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let view = view.filter(|v| v.has_ai() && !v.ai_paused)?;
        let up = view.ai_running || view.ai_starting;
        let waiting = view.ai_stopping
            || self.pending.values().any(|p| {
                matches!(
                    p.command,
                    PendingCommand::Unit("dev_ai_start" | "dev_ai_stop")
                )
            });
        // Named: Localhost has a Start and a Stop of its own.
        let router = haskone_core::catalog::ai_router_name();
        let (id, text, glyph, tone) = if up {
            (
                "ai-stop",
                tr!("stack.stopNamed", name = router),
                "StopIcon",
                stop,
            )
        } else {
            (
                "ai-start",
                tr!("stack.startNamed", name = router),
                "PlayIcon",
                Tone::Accent,
            )
        };
        let button = self
            .btn(id, text, Some(glyph), tone)
            .inert_dimmed(waiting)
            .on_click(cx.listener(move |this, _, window, cx| {
                let command = if up {
                    AppCommand::DevAiStop
                } else {
                    AppCommand::DevAiStart
                };
                this.request(command, None, RequestMeta::default(), window, cx);
                cx.notify();
            }));
        Some(
            div()
                .relative()
                .child(button)
                .child(crate::frontend::layout::anchor_probe(
                    id,
                    self.nav.anchors.clone(),
                ))
                .into_any_element(),
        )
    }

    /// The button that pauses all AI; its tip says what that stops.
    pub(super) fn ai_actions(
        &self,
        view: Option<&DevStackView>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let router = haskone_core::catalog::ai_router_name();
        let paused = view.is_some_and(|v| v.ai_paused);
        let waiting = self
            .pending
            .values()
            .any(|p| matches!(p.command, PendingCommand::Unit("dev_ai_pause")));
        let mut controls = Vec::new();
        // The pause is the stack's: without one there is only the switch in
        // the Agents tab.
        if view.is_some_and(|v| v.set_up) {
            let tip = tr!("stack.ai.tab.pauseNote", router = router);
            let (text, tone) = if paused {
                ("stack.ai.tab.resume", Tone::Accent)
            } else {
                ("stack.ai.tab.pause", Tone::Plain)
            };
            controls.push(
                div()
                    .relative()
                    .child(
                        self.btn(
                            "ai-pause",
                            label(text),
                            Some(if paused { "PlayIcon" } else { "PauseIcon" }),
                            tone,
                        )
                        .inert_dimmed(waiting)
                        .when(!paused, |b| {
                            b.tooltip(move |window, cx| {
                                crate::frontend::widgets::tooltip(tip.clone(), window, cx)
                            })
                        })
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.request(
                                    AppCommand::DevAiPause { on: !paused },
                                    None,
                                    RequestMeta::default(),
                                    window,
                                    cx,
                                );
                                cx.notify();
                            },
                        )),
                    )
                    .child(crate::frontend::layout::anchor_probe(
                        "ai-pause",
                        self.nav.anchors.clone(),
                    ))
                    .into_any_element(),
            );
        }
        controls
    }
}
