//! The Localhost page's host side (milestone M5 of
//! docs/project/phase-1-plan.md): what the page shows, read from the stack's
//! folder with `haskone-core`, and what its buttons do, carried out by the
//! `haskone-dev` command line that sits beside the app. The stack runs on
//! its own, so closing the window leaves it as it is, and the command line
//! and the page always agree.

use std::path::Path;

use haskone_core::part::Part;
use haskone_core::run_state;
use haskone_core::stack::{Stack, has_config};

pub use crate::dev_page::{
    DevAction, DevEditor, DevFinding, DevServer, DevSite, DevStackTarget, DevStackView,
};
use crate::native_runtime::Host;

// The stack folder and the command line live in `dev_cli`, which the tray
// menu uses too.
use crate::dev_cli::cli;
pub(super) use crate::dev_cli::{CLI, launch, run_cli};
pub use crate::dev_cli::{dev_stack_start, dev_stack_stop, root};

/// Reads the stack: settings, run state and sites. `diagnose` adds the
/// findings, which take a moment (ports, file locks, the trust store).
pub fn dev_stack(host: &Host, diagnose: bool) -> Result<DevStackView, String> {
    // A portable copy offers its stack beside itself.
    crate::dev_cli::set_portable(!cfg!(debug_assertions) && crate::updater::status(host).portable);
    let root = root(host)?;
    let platform = haskone_platform::current();
    let mut view = DevStackView {
        root: root.display().to_string(),
        set_up: has_config(&root),
        cli_found: cli().is_some(),
        ..DevStackView::default()
    };
    let read = |part| run_state::read(&root, part, platform.as_ref(), CLI);
    let (web, ai) = (read(Part::Web), read(Part::Ai));
    view.running = web.running();
    view.starting = web.starting.is_some() && !view.running;
    view.stopping = web.stopping;
    view.ai_running = ai.running();
    view.ai_starting = ai.starting.is_some() && !view.ai_running;
    view.ai_stopping = ai.stopping;
    view.ai_failed = ai.failed;
    let stack = if view.set_up {
        match Stack::load(&root) {
            Ok(mut stack) => {
                stack.owner = haskone_brand::PRODUCT_NAME.to_owned();
                Some(stack)
            }
            Err(problem) => {
                view.problem = Some(problem.message);
                None
            }
        }
    } else {
        None
    };
    let listed = |servers: Vec<run_state::ServerState>| {
        servers.into_iter().map(|s| DevServer {
            name: s.name,
            state: s.state,
            reason: s.reason,
            pid: s.pid,
            port: s.port,
            restarts: s.restarts,
        })
    };
    view.servers = listed(web.servers).chain(listed(ai.servers)).collect();
    // A part at rest lists what its start would run.
    for part in Part::ALL {
        if view.servers_of(part).next().is_some() {
            continue;
        }
        let programs = stack.as_ref().map(Stack::programs).unwrap_or_default();
        view.servers.extend(
            programs
                .into_iter()
                .filter(|(name, _)| Part::of(name) == part)
                .map(|(name, port)| DevServer {
                    name,
                    state: "stopped".to_owned(),
                    port,
                    ..DevServer::default()
                }),
        );
    }
    if let Some(stack) = &stack {
        view.sites = sites(stack);
        view.figures = super::dev_figures::look(&root);
        // The catalog installs MariaDB: a database not installed yet shows
        // its logo.
        view.database = stack.database_kind().unwrap_or("mariadb").to_owned();
        view.settings = Some(super::dev_settings::settings_of(stack));
        view.services = super::dev_versions::services(&root, stack, &mut view.sites);
        // A few file checks: cheap enough for every poll, so an editor
        // installed meanwhile shows up.
        let editors = stack.editors();
        // Each is shown with its program's own icon; the Studio and hask
        // Code with the marks drawn here.
        crate::editor_icons::read(
            editors
                .iter()
                .filter(|e| {
                    use haskone_core::editors::{CODE, STUDIO};
                    e.id != STUDIO && e.id != CODE
                })
                .map(|e| (e.id.clone(), e.exe.clone())),
        );
        view.editors = editors
            .into_iter()
            .map(|editor| DevEditor {
                id: editor.id,
                name: editor.name,
            })
            .collect();
    }
    view.studio_install = super::dev_versions::installing(&root, haskone_core::editors::STUDIO);
    view.ai_paused = haskone_core::ai_pause::read(&root.join("data")).is_some();
    if !view.set_up {
        view.found = super::dev_setup::found();
    }
    if let Some(super::dev_ai::Look {
        mut gateways,
        tools,
        runners,
    }) = super::dev_ai::look()
    {
        // The stack's llama.cpp and its models, every poll: a download
        // shows up as it ends.
        if let Some(engine) = stack.as_ref().and_then(super::dev_ai_models::engine) {
            gateways.retain(|g| g.id != engine.id);
            gateways.push(engine);
        }
        // llama.cpp linked behind the router (a marker file; no request to the
        // router).
        if let Some(stack) = stack.as_ref()
            && let Some(router) = gateways.iter().find(|g| g.router).map(|g| g.port)
        {
            let data = stack.path("data");
            for gateway in gateways.iter_mut() {
                gateway.linked =
                    haskone_core::ai_link::linked(&data, &gateway.id, router, gateway.port);
            }
        }
        view.ai = Some(gateways);
        view.ai_pull = super::dev_ai_models::pulling();
        view.ai_search = super::dev_ai_models::searched();
        view.ai_tools = Some(tools);
        view.ai_runners = runners;
    }
    view.test_names = stack
        .as_ref()
        .and_then(|s| test_names(s, platform.as_ref()));
    view.https_trusted = stack
        .as_ref()
        .and_then(|s| https_trusted(s, platform.as_ref()));
    if diagnose && view.cli_found && view.set_up {
        view.findings = Some(findings(&root)?);
    }
    Ok(view)
}

fn sites(stack: &Stack) -> Vec<DevSite> {
    let Some((http, https)) = stack.web_ports() else {
        return Vec::new();
    };
    let (sites, _) = stack.sites();
    let shared = haskone_core::share::Store::load(&stack.path("data")).open_apps();
    sites
        .into_iter()
        .map(|site| {
            let settings = stack.config.sites.get(&site.name);
            let php = settings.map(|s| s.php.clone()).unwrap_or_default();
            let app_port = settings.map_or(0, |s| s.port);
            let app_command = settings.map(|s| s.command.clone()).unwrap_or_default();
            let app_detected = haskone_core::apps::detect(&site.folder).is_some();
            let address = haskone_core::gui::preview_address(&site, http, None, false);
            let test_address = match https {
                Some(port) => haskone_core::sites::address(
                    "https",
                    &format!("{}.{}", site.name, stack.domain()),
                    port,
                ),
                None => haskone_core::sites::address(
                    "http",
                    &format!("{}.{}", site.name, stack.domain()),
                    http,
                ),
            };
            let framework = haskone_core::frameworks::detect(&site.folder)
                .unwrap_or_default()
                .to_owned();
            DevSite {
                shared: shared
                    .iter()
                    .find(|(name, _)| *name == site.name)
                    .map(|(_, address)| address.clone())
                    .unwrap_or_default(),
                changed: last_changed(&site.folder),
                framework,
                app_port,
                app_command,
                app_detected,
                folder: site.folder.display().to_string(),
                name: site.name,
                address,
                test_address,
                php,
                // Filled in with the versions (`dev_versions::services`).
                ..DevSite::default()
            }
        })
        .collect()
}

/// The newest change time of `folder` and the entries right inside it, in
/// seconds since 1970; 0 when none can be read. Files deeper down count
/// only through the folder that holds them, so this stays a few reads.
fn last_changed(folder: &Path) -> u64 {
    let seconds = |meta: std::fs::Metadata| {
        meta.modified()
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |since| since.as_secs())
    };
    let own = std::fs::metadata(folder).map_or(0, seconds);
    let inside = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .take(500)
        .filter_map(|entry| entry.metadata().ok())
        .map(seconds)
        .max()
        .unwrap_or(0);
    own.max(inside)
}

fn findings(root: &Path) -> Result<Vec<DevFinding>, String> {
    let text = run_cli(root, &["diagnose", "--json"])?;
    serde_json::from_str(text.trim()).map_err(|e| format!("diagnose --json: {e}"))
}

/// Carries out a finding's action `number`, which the user confirmed as
/// `text`: refused when the number has come to mean another action.
pub fn dev_stack_fix(host: &Host, number: usize, text: &str) -> Result<String, String> {
    let root = root(host)?;
    let number = number.to_string();
    run_cli(
        &root,
        &["diagnose", "--fix", &number, "--yes", "--expect", text],
    )
}

pub fn dev_stack_open(host: &Host, target: DevStackTarget) -> Result<(), String> {
    let root = root(host)?;
    match target {
        DevStackTarget::Address(address) => {
            if !(address.starts_with("http://") || address.starts_with("https://")) {
                return Err(argus_core::tr!("app.invalidRequest"));
            }
            crate::shell::open_url(&address)
        }
        DevStackTarget::Folder(None) => super::open_folder(&root),
        DevStackTarget::Projects => super::open_folder(&projects_folder(&root)?),
        DevStackTarget::Folder(Some(site)) => {
            let www = projects_folder(&root)?;
            let folder = www.join(&site);
            // Only a folder of the stack's own sites.
            if folder.parent() != Some(www.as_path()) || !folder.is_dir() {
                return Err(argus_core::tr!("app.invalidRequest"));
            }
            super::open_folder(&folder)
        }
        DevStackTarget::Logs => super::open_folder(&root.join("logs")),
        DevStackTarget::ToolSettings(id) => match super::dev_ai::tool_settings(&id) {
            Some(folder) => super::open_folder(&folder),
            None => Err(argus_core::tr!("app.invalidRequest")),
        },
        DevStackTarget::Runner(id) => super::dev_ai::open_runner(&id),
        DevStackTarget::Gui(site) => launch(&root, &["studio", &site]),
        DevStackTarget::GetStudio(site) => {
            if site.is_empty() || site.starts_with('-') {
                return Err(argus_core::tr!("app.invalidRequest"));
            }
            // Forget a failed download's reason before the page looks again.
            let studio = haskone_core::editors::STUDIO;
            haskone_core::versions::clear_progress(&root, studio);
            launch(&root, &["install", studio, "--open", &site])
        }
        DevStackTarget::Editor { site, editor } => {
            // Names, never options: the command line takes them as words.
            if !super::dev_versions::plain(&editor) || site.is_empty() || site.starts_with('-') {
                return Err(argus_core::tr!("app.invalidRequest"));
            }
            launch(&root, &["open", &site, "--in", &editor])
        }
    }
}

/// Connects an AI tool to the AI router, or disconnects it.
pub fn dev_ai_connect(host: &Host, tool: &str, on: bool) -> Result<String, String> {
    super::dev_ai::connect(&root(host)?, tool, on)
}

/// Downloads, loads, unloads or removes a local model of llama.cpp.
pub fn dev_ai_model(
    host: &Host,
    name: &str,
    change: crate::dev_page::DevModelChange,
) -> Result<String, String> {
    super::dev_ai_models::change(&root(host)?, name, change)
}

/// Searches Hugging Face for models; the page shows what is found.
pub fn dev_ai_model_search(query: &str) -> Result<String, String> {
    super::dev_ai_models::search(query).map(|()| String::new())
}

/// Adds every project's `.test` name to the hosts file through the
/// command line, which asks Windows for administrator approval (one UAC
/// prompt) when the app runs with standard rights; its answer is the toast.
pub fn dev_stack_hosts(host: &Host) -> Result<String, String> {
    run_cli(&root(host)?, &["hosts"])
}

/// Trusts the stack's certificate authority for this Windows user
/// (`haskone-dev trust`): Windows asks the user to confirm.
pub fn dev_stack_trust(host: &Host) -> Result<String, String> {
    run_cli(&root(host)?, &["trust"])
}

/// Whether the user trusts the authority that vouches for the stack's
/// HTTPS addresses (`DevStackView::https_trusted`).
fn https_trusted(stack: &Stack, platform: &dyn haskone_platform::Platform) -> Option<bool> {
    stack.web_ports()?.1?;
    let der = haskone_core::certs::Authority::existing(&stack.path("ssl"), stack.domain())?;
    platform.is_ca_trusted(&der).ok()
}

/// Whether the hosts file already lists every project's local-domain name,
/// as `haskone-dev hosts` would write it; none without projects or when the
/// file cannot be read. Reading the file needs no rights.
fn test_names(stack: &Stack, platform: &dyn haskone_platform::Platform) -> Option<bool> {
    let (sites, _) = stack.sites();
    let names: Vec<String> = sites
        .iter()
        .flat_map(|s| s.host_names(stack.domain()))
        .collect();
    if names.is_empty() {
        return None;
    }
    let text = std::fs::read_to_string(platform.hosts_path().ok()?).ok()?;
    Some(haskone_core::hosts::apply(&text, &stack.owner, &names) == text)
}

/// The projects folder as the settings name it, which may lie outside the
/// stack folder; `<root>/www` before the stack is set up.
fn projects_folder(root: &Path) -> Result<std::path::PathBuf, String> {
    if !has_config(root) {
        return Ok(root.join("www"));
    }
    Stack::load(root)
        .map(|stack| stack.www())
        .map_err(|problem| problem.message)
}

#[cfg(test)]
mod tests {
    use super::{DevFinding, DevStackTarget};

    #[test]
    fn reads_what_diagnose_json_writes() {
        let text = r#"[{"actions":[{"kind":"usePort","number":2,"runs":true,"text":"Set [apache] port = 8080 in haskone.toml."}],"details":["node.exe: C:\\x\\node.exe"],"summary":"Port 80 is used by Node.js (node.exe, PID 7)."}]"#;
        let findings: Vec<DevFinding> = serde_json::from_str(text).unwrap();
        assert_eq!(findings[0].actions[0].number, 2);
        assert!(findings[0].actions[0].runs);
        assert_eq!(findings[0].details.len(), 1);
    }

    #[test]
    fn targets_travel_as_tagged_values() {
        let target = DevStackTarget::Folder(Some("hello".into()));
        let value = serde_json::to_value(&target).unwrap();
        assert_eq!(
            value,
            serde_json::json!({"kind": "folder", "value": "hello"})
        );
        let back: DevStackTarget = serde_json::from_value(value).unwrap();
        assert_eq!(back, target);
    }
}
