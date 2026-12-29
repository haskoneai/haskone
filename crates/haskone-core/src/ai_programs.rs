//! Which running programs are AI programs: coding agents, assistant apps,
//! editors built around an assistant and local model runners, known by
//! their executable's name (and folder, where two share a name). From the
//! process list the app already has; nothing is opened or read. An agent
//! that npm installed runs inside `node.exe` and is told by its package's
//! folder in the command line, which is compared here and not kept.
//!
//! What a program starts belongs to it: an agent's figures include the
//! build it runs, unless that is an AI program of its own.

use std::collections::HashMap;

/// An AI program haskone knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Known {
    pub id: &'static str,
    pub name: &'static str,
    pub maker: &'static str,
    /// Its logo in the app's brand logos, when there is one.
    pub logo: Option<&'static str>,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Acts on its own in a terminal or a project.
    Agent,
    /// An assistant's desktop app.
    App,
    /// An editor with an assistant built in.
    Editor,
    /// Runs models on this computer, or routes to them.
    Runner,
}

const fn known(
    id: &'static str,
    name: &'static str,
    maker: &'static str,
    logo: Option<&'static str>,
    kind: Kind,
) -> Known {
    Known {
        id,
        name,
        maker,
        logo,
        kind,
    }
}

const CLAUDE_CODE: Known = known(
    "claude-code",
    "Claude Code",
    "Anthropic",
    Some("claude"),
    Kind::Agent,
);
const CLAUDE_APP: Known = known(
    "claude-app",
    "Claude",
    "Anthropic",
    Some("claude"),
    Kind::App,
);
const COPILOT_CLI: Known = known(
    "copilot-cli",
    "GitHub Copilot CLI",
    "GitHub",
    Some("githubcopilot"),
    Kind::Agent,
);
const COPILOT_APP: Known = known("copilot-app", "Copilot", "Microsoft", None, Kind::App);
/// The interface calls it by `catalog::ai_router_name` instead.
const ROUTER_NAME: &str = "AI router";
/// The stack's own servers, told by their process ids (`server`).
const ROUTER: Known = known(
    "freellmapi",
    ROUTER_NAME,
    haskone_brand::PRODUCT_NAME,
    None,
    Kind::Runner,
);
const LLAMA: Known = known("llamacpp", "llama.cpp", "ggml.ai", None, Kind::Runner);

/// By the executable's name, lower case and without `.exe`.
const PROGRAMS: &[(&str, Known)] = &[
    (
        "codex",
        known("codex", "Codex CLI", "OpenAI", Some("openai"), Kind::Agent),
    ),
    (
        "gemini",
        known(
            "gemini-cli",
            "Gemini CLI",
            "Google",
            Some("googlegemini"),
            Kind::Agent,
        ),
    ),
    (
        "qwen",
        known("qwen-code", "Qwen Code", "Qwen", Some("qwen"), Kind::Agent),
    ),
    (
        "opencode",
        known("opencode", "OpenCode", "SST", None, Kind::Agent),
    ),
    (
        "aider",
        known("aider", "Aider", "Aider AI", None, Kind::Agent),
    ),
    ("goose", known("goose", "Goose", "Block", None, Kind::Agent)),
    (
        "chatgpt",
        known(
            "chatgpt-app",
            "ChatGPT",
            "OpenAI",
            Some("openai"),
            Kind::App,
        ),
    ),
    (
        "perplexity",
        known(
            "perplexity-app",
            "Perplexity",
            "Perplexity",
            Some("perplexity"),
            Kind::App,
        ),
    ),
    (
        "cursor",
        known(
            "cursor",
            "Cursor",
            "Anysphere",
            Some("cursor"),
            Kind::Editor,
        ),
    ),
    (
        "windsurf",
        known(
            "windsurf",
            "Windsurf",
            "Windsurf",
            Some("windsurf"),
            Kind::Editor,
        ),
    ),
    (
        "antigravity",
        known("antigravity", "Antigravity", "Google", None, Kind::Editor),
    ),
    (
        "ollama",
        known("ollama", "Ollama", "Ollama", Some("ollama"), Kind::Runner),
    ),
    (
        "ollama app",
        known("ollama", "Ollama", "Ollama", Some("ollama"), Kind::Runner),
    ),
    (
        "lm studio",
        known(
            "lmstudio",
            "LM Studio",
            "Element Labs",
            Some("lmstudio"),
            Kind::Runner,
        ),
    ),
    ("llama-server", LLAMA),
    ("llama-cli", LLAMA),
    (
        "koboldcpp",
        known("koboldcpp", "KoboldCpp", "LostRuins", None, Kind::Runner),
    ),
    (
        "jan",
        known("jan", "Jan", "Menlo Research", None, Kind::Runner),
    ),
];

/// Agents that npm installs, by their package's folder.
const PACKAGES: &[(&str, &str)] = &[
    ("/node_modules/@openai/codex/", "codex"),
    ("/node_modules/@google/gemini-cli/", "gemini"),
    ("/node_modules/@qwen-code/qwen-code/", "qwen"),
    ("/node_modules/opencode-ai/", "opencode"),
];

/// The AI program a script runtime runs, by its command line.
fn scripted(command: &str) -> Option<Known> {
    let command = command.to_ascii_lowercase().replace('\\', "/");
    if command.contains("/node_modules/@anthropic-ai/claude-code/") {
        return Some(CLAUDE_CODE);
    }
    if command.contains("/node_modules/@github/copilot/") {
        return Some(COPILOT_CLI);
    }
    let (_, exe) = PACKAGES.iter().find(|(part, _)| command.contains(part))?;
    PROGRAMS
        .iter()
        .find(|(name, _)| name == exe)
        .map(|(_, known)| *known)
}

/// The AI program a process is, by its file name, full path and command
/// line.
pub fn identify(name: &str, path: Option<&str>, command: Option<&str>) -> Option<Known> {
    let name = name.to_ascii_lowercase();
    let name = name.strip_suffix(".exe").unwrap_or(&name);
    // A packaged app, or an app an installer keeps in its own folder.
    let path = path.unwrap_or("").to_ascii_lowercase();
    let packaged = path.contains("\\windowsapps\\");
    match name {
        "claude" if packaged || path.contains("\\anthropicclaude\\") => Some(CLAUDE_APP),
        "claude" => Some(CLAUDE_CODE),
        "copilot" if packaged => Some(COPILOT_APP),
        "copilot" => Some(COPILOT_CLI),
        "node" | "bun" => scripted(command?),
        _ => PROGRAMS
            .iter()
            .find(|(exe, _)| *exe == name)
            .map(|(_, known)| *known),
    }
}

/// The AI program one of the stack's own servers is, by its program name.
/// They run in shared runtimes, so their executables do not tell.
pub fn server(program: &str) -> Option<Known> {
    [
        (crate::freellmapi::PROGRAM, ROUTER),
        (crate::llamacpp::PROGRAM, LLAMA),
    ]
    .into_iter()
    .find(|(name, _)| *name == program)
    .map(|(_, known)| known)
}

/// The program the stack's AI servers count as together when what runs is
/// listed: the router and the local servers behind it are one to the user,
/// haskone AI. `server` tells them apart where each matters.
pub fn stack_ai(program: &str) -> Option<Known> {
    server(program).map(|_| ROUTER)
}

/// A process as the grouping needs it.
#[derive(Debug, Clone, Copy)]
pub struct Process {
    pub pid: u32,
    pub ppid: u32,
    /// When it started, milliseconds since 1970.
    pub born: i64,
    /// The AI program it is, when it is one.
    pub known: Option<Known>,
}

/// An AI program that runs, with every process that belongs to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Running {
    pub known: Known,
    /// How many times it was started: processes of it not started by it.
    pub instances: usize,
    /// Its processes and those they started, oldest first.
    pub pids: Vec<u32>,
    /// When the oldest started.
    pub born: i64,
}

/// The AI programs among `processes`, agents first, then by name. Each
/// process belongs to the nearest AI program above it; a parent must have
/// started before its child, as Windows uses process ids again.
pub fn running(processes: &[Process]) -> Vec<Running> {
    let by_pid: HashMap<u32, &Process> = processes.iter().map(|p| (p.pid, p)).collect();
    let parent = |p: &Process| {
        by_pid
            .get(&p.ppid)
            .copied()
            .filter(|q| q.pid != p.pid && q.born <= p.born)
    };
    let owner = |p: &Process| {
        let mut at = Some(p);
        // No tree is this deep; equal start times could make a circle.
        for _ in 0..64 {
            let here = at?;
            if here.known.is_some() {
                return here.known;
            }
            at = parent(here);
        }
        None
    };
    let mut sorted: Vec<&Process> = processes.iter().collect();
    sorted.sort_by_key(|p| (p.born, p.pid));
    let mut found: Vec<Running> = Vec::new();
    for process in sorted {
        let Some(known) = owner(process) else {
            continue;
        };
        let at = match found.iter().position(|r| r.known.id == known.id) {
            Some(at) => at,
            None => {
                found.push(Running {
                    known,
                    instances: 0,
                    pids: Vec::new(),
                    born: process.born,
                });
                found.len() - 1
            }
        };
        found[at].pids.push(process.pid);
        let above = parent(process).and_then(&owner);
        if process.known.is_some() && above.is_none_or(|a| a.id != known.id) {
            found[at].instances += 1;
        }
    }
    let rank = |kind: Kind| match kind {
        Kind::Agent => 0,
        Kind::App => 1,
        Kind::Editor => 2,
        Kind::Runner => 3,
    };
    found.sort_by(|a, b| {
        (rank(a.known.kind), a.known.name).cmp(&(rank(b.known.kind), b.known.name))
    });
    found
}

#[cfg(test)]
mod tests {
    use super::{Kind, Process, identify, running, server, stack_ai};

    fn process(pid: u32, ppid: u32, born: i64, exe: &str) -> Process {
        Process {
            pid,
            ppid,
            born,
            known: identify(exe, None, None),
        }
    }

    #[test]
    fn programs_that_share_a_name_are_told_apart_by_their_folder() {
        let id = |name: &str, path: &str| identify(name, Some(path), None).map(|k| k.id);
        assert_eq!(
            id("claude.exe", r"C:\Users\dev\.local\bin\claude.exe"),
            Some("claude-code")
        );
        assert_eq!(
            id(
                "Claude.exe",
                r"C:\Program Files\WindowsApps\Claude_1.0_x64__abc\app\Claude.exe"
            ),
            Some("claude-app")
        );
        assert_eq!(
            id(
                "claude.exe",
                r"C:\Users\dev\AppData\Local\AnthropicClaude\app-1.0\claude.exe"
            ),
            Some("claude-app")
        );
        assert_eq!(
            id("copilot.exe", r"C:\Tools\copilot.exe"),
            Some("copilot-cli")
        );
        assert_eq!(id("node.exe", r"C:\node\node.exe"), None);
        let node = |command: &str| identify("node.exe", None, Some(command)).map(|k| k.id);
        assert_eq!(
            node(r#""node" "C:\npm\node_modules\@openai\codex\bin\codex.js""#),
            Some("codex")
        );
        assert_eq!(
            node("node /npm/node_modules/@anthropic-ai/claude-code/cli.js"),
            Some("claude-code")
        );
        assert_eq!(node("node server.js --about codex"), None);
        assert_eq!(
            identify("Ollama App.exe", None, None).unwrap().kind,
            Kind::Runner
        );
        assert_eq!(server("llamacpp").unwrap().id, "llamacpp");
        assert_eq!(server("apache"), None);
    }

    #[test]
    fn the_stacks_ai_servers_run_as_one_program() {
        let list: Vec<Process> = [crate::freellmapi::PROGRAM, crate::llamacpp::PROGRAM]
            .into_iter()
            .enumerate()
            .map(|(at, name)| Process {
                pid: at as u32 + 1,
                ppid: 0,
                born: 10,
                known: stack_ai(name),
            })
            .collect();
        let found = running(&list);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].known.id, crate::freellmapi::ID);
        assert_eq!(found[0].pids, [1, 2]);
        assert_eq!(stack_ai("apache"), None);
    }

    #[test]
    fn what_a_program_starts_belongs_to_it_unless_it_is_one_itself() {
        let list = [
            process(1, 0, 10, "explorer.exe"),
            process(2, 1, 20, "cursor.exe"),
            process(3, 2, 21, "cursor.exe"),
            process(4, 3, 30, "claude.exe"),
            process(5, 4, 40, "cargo.exe"),
            process(6, 1, 50, "claude.exe"),
        ];
        let found = running(&list);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].known.id, "claude-code");
        assert_eq!(found[0].instances, 2);
        assert_eq!(found[0].pids, [4, 5, 6]);
        assert_eq!(found[1].known.id, "cursor");
        assert_eq!(found[1].instances, 1);
        assert_eq!(found[1].pids, [2, 3]);
    }

    #[test]
    fn a_reused_parent_id_adopts_nothing_older() {
        let list = [
            process(4, 9, 100, "claude.exe"),
            process(5, 4, 40, "notepad.exe"),
        ];
        assert_eq!(running(&list)[0].pids, [4]);
        // Started in the same moment, each the other's parent.
        let circle = [process(7, 8, 5, "a.exe"), process(8, 7, 5, "b.exe")];
        assert!(running(&circle).is_empty());
    }
}
