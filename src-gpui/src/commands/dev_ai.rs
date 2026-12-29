//! The Localhost page's AI section: the AI gateways that answer on this
//! computer (`haskone_core::ai`), the AI tools installed on it
//! (`haskone_core::ai_tools`) and the apps that run models, with the models
//! they keep (`haskone_core::local_runners`). A look asks a few local ports, each of which
//! can take up to its connect timeout when nothing listens, and checks a few
//! hundred file names, so it runs on a thread of its own at most every ten
//! seconds while the page polls; each poll returns the last result at once.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use haskone_core::ai::{self, Gateway};
use haskone_core::ai_connect;
use haskone_core::ai_tools::{self, Tool};
use haskone_core::local_runners::{self, Runner};

use crate::dev_page::{DevAiRunner, DevAiTool, DevGateway, DevKeptModel};

/// How long a look's result stands before the next poll starts another.
const FRESH: Duration = Duration::from_secs(10);

/// What a look found.
#[derive(Clone)]
pub(super) struct Look {
    pub gateways: Vec<DevGateway>,
    pub tools: Vec<DevAiTool>,
    pub runners: Vec<DevAiRunner>,
}

#[derive(Default)]
struct Looks {
    last: Option<Look>,
    /// When the last look started; none before the first.
    started: Option<Instant>,
    running: bool,
}

static LOOKS: Mutex<Looks> = Mutex::new(Looks {
    last: None,
    started: None,
    running: false,
});

/// What the last look found, none before the first has
/// finished; starts a new look in the background when the last one is
/// stale.
pub(super) fn look() -> Option<Look> {
    let mut looks = LOOKS.lock().unwrap_or_else(|e| e.into_inner());
    let stale = looks.started.is_none_or(|at| at.elapsed() >= FRESH);
    if stale && !looks.running {
        looks.running = true;
        looks.started = Some(Instant::now());
        let spawned = std::thread::Builder::new()
            .name("ai-gateways".into())
            .spawn(|| {
                let gateways: Vec<DevGateway> = ai::find(&ai::ask).iter().map(convert).collect();
                let places = ai_tools::Places::here();
                let router = gateways.iter().find(|g| g.router).map(|g| g.port);
                let tools = ai_tools::installed(&places)
                    .iter()
                    .map(|tool| {
                        let mut page = convert_tool(tool);
                        page.connected = router
                            .zip(places.home.as_deref())
                            .is_some_and(|(port, home)| ai_connect::connected(home, tool.id, port));
                        page
                    })
                    .collect();
                let runners = local_runners::find(&local_runners::Places::here())
                    .iter()
                    .map(convert_runner)
                    .collect();
                let mut looks = LOOKS.lock().unwrap_or_else(|e| e.into_inner());
                looks.last = Some(Look {
                    gateways,
                    tools,
                    runners,
                });
                looks.running = false;
            });
        if spawned.is_err() {
            looks.running = false;
        }
    }
    looks.last.clone()
}

/// Points an installed tool at the AI router the last look found, or puts
/// its own settings back (`haskone_core::ai_connect`). What a connection
/// replaced is kept in the stack folder's `data/ai-connections.json`. The
/// next poll looks again, so the page shows the change.
pub(super) fn connect(root: &std::path::Path, id: &str, on: bool) -> Result<String, String> {
    let places = ai_tools::Places::here();
    let tool = ai_tools::installed(&places)
        .into_iter()
        .find(|t| t.id == id && ai_connect::connectable(t.id))
        .ok_or_else(|| argus_core::tr!("app.invalidRequest"))?;
    let home = places
        .home
        .ok_or_else(|| argus_core::tr!("app.invalidRequest"))?;
    let state = root.join("data").join("ai-connections.json");
    let router_name = haskone_core::catalog::ai_router_name();
    let said = if on {
        let port = LOOKS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .last
            .as_ref()
            .and_then(|look| look.gateways.iter().find(|g| g.router).map(|g| g.port))
            .ok_or_else(|| {
                argus_core::tr!("stack.ai.connectNeedsRouter", router = router_name.clone())
            })?;
        let key = ai_connect::unified_key(port)?;
        ai_connect::connect(&home, tool.id, port, &key, &state)?;
        argus_core::tr!(
            "stack.ai.connectDone",
            tool = tool.name,
            router = router_name
        )
    } else {
        ai_connect::disconnect(&home, tool.id, &state)?;
        argus_core::tr!("stack.ai.disconnectDone", tool = tool.name)
    };
    // The page shows the change at its next poll.
    LOOKS.lock().unwrap_or_else(|e| e.into_inner()).started = None;
    Ok(said)
}

/// The settings folder of an installed tool, looked up again by its id so
/// the page can name only folders the search found.
pub(super) fn tool_settings(id: &str) -> Option<std::path::PathBuf> {
    ai_tools::config_folder(&ai_tools::Places::here(), id)
}

/// Opens an installed app that runs models, looked up again by its id so
/// the page can start only programs the search found, with the user's
/// normal privileges.
pub(super) fn open_runner(id: &str) -> Result<(), String> {
    let missing = || argus_core::tr!("host.fileMissing");
    let program = local_runners::find(&local_runners::Places::here())
        .into_iter()
        .find(|r| r.id == id)
        .and_then(|r| r.program)
        .ok_or_else(missing)?;
    let command = argus_app::tasks::quote(program.to_str().ok_or_else(missing)?);
    argus_app::tasks::launch(0, command, false).map_err(|e| {
        argus_core::os_message::io_error(&std::io::Error::from_raw_os_error(e.code as i32))
    })
}

fn convert_runner(runner: &Runner) -> DevAiRunner {
    DevAiRunner {
        id: runner.id.to_owned(),
        name: runner.name.to_owned(),
        installed: runner.program.is_some(),
        models: runner
            .models
            .iter()
            .map(|m| DevKeptModel {
                name: m.name.clone(),
                size: m.size,
            })
            .collect(),
    }
}

fn convert(gateway: &Gateway) -> DevGateway {
    DevGateway {
        id: gateway.id.to_owned(),
        name: gateway.name.clone(),
        based_on: gateway.based_on.map(str::to_owned),
        port: gateway.port,
        api: gateway.api.clone(),
        dashboard: gateway.dashboard.clone(),
        version: gateway.version.clone(),
        models: gateway.models,
        router: gateway.router,
        linked: false,
        local_models: Vec::new(),
    }
}

fn convert_tool(tool: &Tool) -> DevAiTool {
    DevAiTool {
        id: tool.id.to_owned(),
        name: tool.name.to_owned(),
        maker: tool.maker.to_owned(),
        kind: tool.kind.to_owned(),
        version: tool.version.clone(),
        has_settings: tool.config.is_some(),
        openai_compatible: tool.openai_compatible,
        connectable: ai_connect::connectable(tool.id),
        connected: false,
    }
}

#[cfg(test)]
mod tests {
    use super::{convert, convert_tool};
    use haskone_core::ai::Gateway;
    use haskone_core::ai_tools::Tool;

    #[test]
    fn carries_every_field_to_the_page() {
        let gateway = Gateway {
            id: "ollama",
            name: "Ollama".into(),
            based_on: None,
            port: 11434,
            api: "http://127.0.0.1:11434/v1".into(),
            dashboard: None,
            version: Some("0.12.3".into()),
            models: Some(2),
            router: false,
        };
        let page = convert(&gateway);
        assert_eq!(page.id, "ollama");
        assert_eq!(page.port, 11434);
        assert_eq!(page.api, gateway.api);
        assert_eq!(page.version.as_deref(), Some("0.12.3"));
        assert_eq!(page.models, Some(2));
        assert!(!page.router);
    }

    #[test]
    fn a_tool_reaches_the_page_without_its_paths() {
        let tool = Tool {
            id: "codex",
            name: "Codex CLI",
            maker: "OpenAI",
            kind: "cli",
            path: "C:/tools/codex.cmd".into(),
            version: Some("0.41.0".into()),
            config: Some("C:/home/.codex".into()),
            openai_compatible: true,
        };
        let page = convert_tool(&tool);
        assert_eq!(page.id, "codex");
        assert_eq!(page.kind, "cli");
        assert!(page.has_settings);
        assert!(page.openai_compatible);
        assert_eq!(page.version.as_deref(), Some("0.41.0"));
    }
}
