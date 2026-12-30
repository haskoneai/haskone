//! The Intelligence page's Agents tab: the product's own AI router (the
//! catalog's AI router, run as the stack's `ai` server) with its state,
//! address and dashboard, and hask, its assistant, then the AI tools installed on this computer
//! (Claude Code, Codex, the Claude and ChatGPT apps, …), each to connect to
//! the router where that is possible. The host finds them in the background
//! (`commands::dev_ai`); nothing here sends a prompt or a key.

use super::desk::{DeskCell, DeskColumn, DeskGroup, DeskPane, DeskRow};
use super::*;
use crate::app_command::{AppCommand, PendingCommand, RequestMeta};
use crate::commands::{DevStackTarget, DevStackView};
use crate::dev_page::{DevAiTool, DevGateway};
use crate::frontend::logos;
use crate::frontend::widgets::{ButtonExt, ToastKind, Tone};
use haskone_core::freellmapi;

const ROUTER_KEY: &str = "router";
const HASK_KEY: &str = "hask";

/// How the router stands.
struct Router<'a> {
    gateway: Option<&'a DevGateway>,
    state: String,
    tone: &'static str,
    /// What to do about it, when there is something.
    note: Option<String>,
    error: Option<String>,
    installed: bool,
}

fn router_of(view: &DevStackView) -> Router<'_> {
    let service = view.services.iter().find(|s| s.id == freellmapi::ID);
    let installed = service.is_some_and(|s| {
        s.versions
            .iter()
            .any(|v| matches!(v.state.as_str(), "inUse" | "installed"))
    });
    let enabled = service.is_none_or(|s| s.enabled);
    let install = service.and_then(|s| s.installing.as_ref());
    let server = view.servers.iter().find(|s| s.name == freellmapi::PROGRAM);
    // One that answers counts, even one the stack does not run.
    let gateway = view.ai.iter().flatten().find(|g| g.router);
    let (state, tone) = if gateway.is_some() {
        (label("stack.state.running"), "ok")
    } else if view.ai_paused {
        (label("stack.ai.paused"), "off")
    } else if install.is_some_and(|i| i.error.is_none()) {
        (label("stack.versions.installingThis"), "busy")
    } else if !installed {
        (label("stack.ai.notInstalled"), "off")
    } else if !enabled {
        (label("stack.ai.off"), "off")
    } else {
        match server.map(|s| s.state.as_str()) {
            Some(known @ ("starting" | "restarting" | "stopping")) => {
                (label(&format!("stack.state.{known}")), "busy")
            }
            Some("failed") => (label("stack.state.failed"), "warn"),
            _ => (label("stack.state.stopped"), "off"),
        }
    };
    let waits = gateway.is_none() && !view.ai_paused && installed && enabled;
    let note = if waits && !view.running {
        Some(label("stack.ai.withServer"))
    } else if waits && server.is_none() {
        // A running stack without it was started before the install.
        Some(label("stack.ai.restartToRun"))
    } else {
        None
    };
    Router {
        gateway,
        state,
        tone,
        note,
        error: install
            .and_then(|i| i.error.clone())
            .or_else(|| server.and_then(|s| s.reason.clone())),
        installed,
    }
}

fn tool_key(tool: &DevAiTool) -> String {
    format!("tool:{}", tool.id)
}

fn tool_text(tool: &DevAiTool) -> String {
    if tool.kind == "app" {
        tr!("stack.ai.toolApp", maker = tool.maker.clone())
    } else {
        tr!("stack.ai.toolCli", maker = tool.maker.clone())
    }
}

impl Desktop {
    pub(super) fn ai_tools_table(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let view = self.held.dev_stack.get().cloned();
        let router = view.as_ref().map(router_of);
        let name = haskone_core::catalog::ai_router_name();
        let mut above = Vec::new();
        if let Some(error) = router.as_ref().and_then(|r| r.error.clone()) {
            above.push(self.desk_note(error, true));
        }
        let mut groups = Vec::new();
        if let Some((router, view)) = router.as_ref().zip(view.as_ref()) {
            groups.push(DeskGroup {
                title: haskone_brand::PRODUCT_NAME.into(),
                rows: vec![
                    self.ai_router_row(&name, router, view, cx),
                    self.ai_hask_row(router, cx),
                ],
                controls: Vec::new(),
                empty: String::new(),
            });
        }
        let tools = view.as_ref().and_then(|v| v.ai_tools.as_ref());
        let runs = router.as_ref().is_some_and(|r| r.gateway.is_some());
        groups.push(DeskGroup {
            title: label("stack.ai.tools.installed"),
            rows: tools
                .into_iter()
                .flatten()
                .map(|tool| self.ai_tool_row(tool, &name, runs, cx))
                .collect(),
            controls: Vec::new(),
            empty: label(if tools.is_some() {
                "stack.ai.tab.noTools"
            } else {
                "stack.ai.looking"
            }),
        });
        let selected = self.desk("ai").selected.clone().unwrap_or_default();
        let pane = if selected == ROUTER_KEY {
            router.as_ref().map(|r| self.ai_router_pane(&name, r, cx))
        } else {
            tools
                .into_iter()
                .flatten()
                .find(|tool| tool_key(tool) == selected)
                .map(|tool| self.ai_tool_pane(tool, &name, runs, cx))
        };
        let column = |name: String, width, figures, least| DeskColumn {
            name,
            width,
            figures,
            least,
        };
        let columns = vec![
            column(label("performance.disk.page.details"), None, false, 640.),
            column(label("details.version"), Some(100.), false, 760.),
            column(label("common.status"), Some(170.), false, 480.),
            column(String::new(), Some(130.), true, 0.),
        ];
        self.desk_table("ai", above, columns, groups, pane, window, cx)
    }

    fn ai_router_row(
        &self,
        name: &str,
        router: &Router,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> DeskRow {
        let facts = match router.gateway {
            Some(gateway) => {
                let mut facts: Vec<String> = Vec::new();
                facts.extend(gateway.models.map(|m| tr!("stack.ai.models", count = m)));
                facts.push(gateway.api.clone());
                facts.join(" · ")
            }
            None => router
                .note
                .clone()
                .unwrap_or_else(|| label("stack.ai.routerSummary")),
        };
        let button = match router.gateway {
            Some(gateway) => self.ai_dashboard("ai-router-open", gateway, Tone::Plain, cx),
            None if !router.installed => {
                let service = view.services.iter().find(|s| s.id == freellmapi::ID);
                self.ai_install_button("ai-router-install", service, view.cli_found, cx)
            }
            None => None,
        };
        DeskRow {
            nested: false,
            key: ROUTER_KEY.into(),
            icon: self.brand_mark(),
            name: name.to_owned(),
            terms: vec![facts.clone()],
            cells: vec![
                DeskCell::text(facts),
                router
                    .gateway
                    .and_then(|g| g.version.clone())
                    .map_or_else(DeskCell::none, DeskCell::text),
                DeskCell::state(router.state.clone(), router.tone),
                button.map_or_else(DeskCell::none, DeskCell::buttons),
            ],
            button: None,
        }
    }

    /// hask, the assistant built in: it needs no setup, and opens in its tab.
    fn ai_hask_row(&self, router: &Router, cx: &mut Context<Self>) -> DeskRow {
        let what = label("stack.ai.haskSummary");
        let open = self
            .btn_small(
                "ai-hask-open",
                label("stack.open"),
                Some("ChatIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.desk_open("ai", "chat", cx);
                this.poll_ai_router(window, cx);
                cx.notify();
            }))
            .into_any_element();
        DeskRow {
            nested: false,
            key: HASK_KEY.into(),
            icon: self.glyph("ChatIcon"),
            name: haskone_brand::AI_NAME.to_owned(),
            terms: vec![what.clone()],
            cells: vec![
                DeskCell::text(what),
                DeskCell::none(),
                if router.gateway.is_some() {
                    DeskCell::state(label("stack.ai.haskReady"), "ok")
                } else {
                    DeskCell::state(router.state.clone(), router.tone)
                },
                DeskCell::buttons(open),
            ],
            button: None,
        }
    }

    fn ai_router_pane(&self, name: &str, router: &Router, cx: &mut Context<Self>) -> DeskPane {
        let mut facts = vec![(label("common.status"), router.state.clone())];
        let mut more = Vec::new();
        if let Some(gateway) = router.gateway {
            facts.extend(
                gateway
                    .models
                    .map(|m| (label("stack.ai.local.models"), theme::count(m as f64))),
            );
            facts.push((label("stack.ai.apiAddress"), gateway.api.clone()));
            let mut buttons = vec![self.ai_copy_address("ai-router-copy", gateway, cx)];
            buttons.extend(self.ai_dashboard("ai-router-page", gateway, Tone::Accent, cx));
            more.push(self.desk_buttons(buttons));
        }
        more.push(self.ai_pane_note(label("stack.ai.routerSummary")));
        more.extend(router.note.clone().map(|note| self.ai_pane_note(note)));
        DeskPane {
            icon: self.brand_mark(),
            name: name.to_owned(),
            about: router.state.clone(),
            facts,
            more,
        }
    }

    fn ai_tool_row(
        &self,
        tool: &DevAiTool,
        router: &str,
        runs: bool,
        cx: &mut Context<Self>,
    ) -> DeskRow {
        let what = tool_text(tool);
        DeskRow {
            nested: false,
            key: tool_key(tool),
            icon: self.ai_tool_icon(tool),
            name: tool.name.clone(),
            terms: vec![tool.maker.clone(), what.clone()],
            cells: vec![
                DeskCell::text(what),
                tool.version
                    .clone()
                    .map_or_else(DeskCell::none, DeskCell::text),
                if tool.connected {
                    DeskCell::state(
                        tr!("stack.ai.toolConnected", router = router.to_owned()),
                        "ok",
                    )
                } else {
                    DeskCell::state(label("stack.ai.toolInstalled"), "off")
                },
                if tool.connectable {
                    DeskCell::buttons(self.ai_connect_button("row", tool, runs, cx))
                } else {
                    DeskCell::none()
                },
            ],
            button: None,
        }
    }

    fn ai_tool_pane(
        &self,
        tool: &DevAiTool,
        router: &str,
        runs: bool,
        cx: &mut Context<Self>,
    ) -> DeskPane {
        let mut facts = Vec::new();
        facts.extend(
            tool.version
                .clone()
                .map(|version| (label("details.version"), version)),
        );
        let router = router.to_owned();
        let note = if tool.connected {
            tr!("stack.ai.toolConnected", router = router)
        } else if tool.connectable {
            tr!("stack.ai.toolCanConnect", router = router)
        } else if tool.openai_compatible {
            tr!("stack.ai.toolCanRoute", router = router)
        } else {
            label("stack.ai.toolOwnAccount")
        };
        let mut buttons = Vec::new();
        if tool.connectable {
            buttons.push(self.ai_connect_button("pane", tool, runs, cx));
        } else if tool.openai_compatible
            && let Some(gateway) = self
                .held
                .dev_stack
                .get()
                .and_then(|v| v.ai.iter().flatten().find(|g| g.router))
        {
            buttons.push(self.ai_copy_address("ai-tool-copy", gateway, cx));
        }
        if tool.has_settings {
            let id = tool.id.clone();
            buttons.push(
                self.btn_small(
                    "ai-tool-settings",
                    label("stack.ai.toolSettings"),
                    Some("FolderOpenIcon"),
                    Tone::Plain,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.stack_open(DevStackTarget::ToolSettings(id.clone()), window, cx)
                }))
                .into_any_element(),
            );
        }
        let mut more = Vec::new();
        if !buttons.is_empty() {
            more.push(self.desk_buttons(buttons));
        }
        more.push(self.ai_pane_note(note));
        DeskPane {
            icon: self.ai_tool_icon(tool),
            name: tool.name.clone(),
            about: tool_text(tool),
            facts,
            more,
        }
    }

    fn ai_tool_icon(&self, tool: &DevAiTool) -> AnyElement {
        let logo = logos::for_ai(&tool.name).or_else(|| logos::for_ai(&tool.maker));
        self.stack_logo(logo, "CodeIcon")
    }

    /// Connect (after a confirmation that says what changes) while the
    /// router runs, or Disconnect; dimmed while either request waits.
    fn ai_connect_button(
        &self,
        place: &str,
        tool: &DevAiTool,
        runs: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let waiting = self
            .pending
            .values()
            .any(|p| matches!(p.command, PendingCommand::Unit("dev_ai_connect")));
        let id = tool.id.clone();
        let name = tool.name.clone();
        let connected = tool.connected;
        let send = move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
            this.request(
                AppCommand::DevAiConnect {
                    tool: id.clone(),
                    on: !connected,
                },
                None,
                RequestMeta::default(),
                window,
                cx,
            );
            cx.notify();
        };
        let text = if connected {
            "stack.ai.disconnect"
        } else {
            "stack.ai.connect"
        };
        self.btn_small(
            SharedString::from(format!("ai-tool-connect-{place}-{}", tool.id)),
            label(text),
            Some(if connected {
                "CloseIcon"
            } else {
                "TransferIcon"
            }),
            Tone::Plain,
        )
        .inert_dimmed(waiting || !(connected || runs))
        .on_click(cx.listener(move |this, _, window, cx| {
            if connected {
                send(this, window, cx);
                return;
            }
            let router = haskone_core::catalog::ai_router_name();
            this.ask(
                tr!(
                    "stack.ai.connectTitle",
                    tool = name.clone(),
                    router = router.clone()
                ),
                tr!("stack.ai.connectAsk", tool = name.clone(), router = router),
                label("stack.ai.connect"),
                false,
                send.clone(),
                window,
                cx,
            )
        }))
        .into_any_element()
    }

    /// The router's address and dashboard, at hand over the Overview.
    pub(super) fn ai_router_actions(
        &self,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(gateway) = view.ai.iter().flatten().find(|g| g.router) else {
            return Vec::new();
        };
        let mut buttons = vec![self.ai_copy_address("ai-copy-address", gateway, cx)];
        buttons.extend(self.ai_dashboard("ai-open-dashboard", gateway, Tone::Plain, cx));
        buttons
    }

    pub(super) fn ai_dashboard(
        &self,
        id: &'static str,
        gateway: &DevGateway,
        tone: Tone,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let page = gateway.dashboard.clone()?;
        Some(
            self.btn_small(id, label("stack.ai.dashboard"), Some("ExternalIcon"), tone)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.stack_open(DevStackTarget::Address(page.clone()), window, cx)
                }))
                .into_any_element(),
        )
    }

    pub(super) fn ai_copy_address(
        &self,
        id: &'static str,
        gateway: &DevGateway,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let api = gateway.api.clone();
        self.btn_small(id, label("stack.ai.copy"), Some("CopyIcon"), Tone::Plain)
            .on_click(cx.listener(move |this, _, _, cx| {
                // Fixture input must not overwrite the user's clipboard.
                if this.options.fixture.is_none() {
                    cx.write_to_clipboard(ClipboardItem::new_string(api.clone()));
                }
                this.notify_toast_for(
                    ToastKind::Success,
                    tr!("actions.copied", what = label("stack.ai.apiAddress")),
                    1800,
                );
                cx.notify();
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::router_of;
    use crate::commands::DevStackView;
    use crate::dev_page::{DevGateway, DevServer, DevService, DevVersion};

    #[test]
    fn the_router_says_what_it_waits_for() {
        let mut view = DevStackView {
            services: vec![DevService {
                id: "freellmapi".into(),
                enabled: true,
                versions: vec![DevVersion {
                    name: "1".into(),
                    state: "inUse".into(),
                }],
                ..DevService::default()
            }],
            ..DevStackView::default()
        };
        // Installed, and the server is stopped: it starts with it.
        let router = router_of(&view);
        assert!(router.installed && router.note.is_some());
        assert_eq!(router.tone, "off");
        // It failed: the reason shows, and no hint to restart.
        view.running = true;
        view.servers = vec![DevServer {
            name: "ai".into(),
            state: "failed".into(),
            reason: Some("port in use".into()),
            ..DevServer::default()
        }];
        let router = router_of(&view);
        assert_eq!(router.tone, "warn");
        assert_eq!(router.error.as_deref(), Some("port in use"));
        assert!(router.note.is_none());
        // One that answers counts, whoever runs it.
        view.ai = Some(vec![DevGateway {
            router: true,
            ..DevGateway::default()
        }]);
        assert_eq!(router_of(&view).tone, "ok");
    }
}
