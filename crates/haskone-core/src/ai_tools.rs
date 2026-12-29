//! The AI coding tools and assistant apps installed on this computer, for
//! the Localhost page's AI section: Claude Code, Codex, Gemini CLI and the
//! like, found by their command on `PATH` (and where their installers put
//! them) or inside the extension that brings them to a code editor, plus the
//! Claude and ChatGPT desktop apps. Detection only: nothing
//! here runs a tool, reads its settings or changes them. A tool's version
//! is read from the npm package beside its command when it has one.

use std::fs;
use std::path::{Path, PathBuf};

/// A tool found on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tool {
    pub id: &'static str,
    pub name: &'static str,
    /// Who makes it, for its logo and the card's description.
    pub maker: &'static str,
    /// `cli` (a command line agent) or `app` (a desktop app).
    pub kind: &'static str,
    /// The command or program found.
    pub path: PathBuf,
    pub version: Option<String>,
    /// Its settings folder, when it exists.
    pub config: Option<PathBuf>,
    /// It can take an OpenAI-compatible base address, such as the AI
    /// router's, in its own settings.
    pub openai_compatible: bool,
}

/// The folders the search looks in, as the environment names them.
#[derive(Debug, Clone, Default)]
pub struct Places {
    /// The `PATH` folders, in order.
    pub path: Vec<PathBuf>,
    pub home: Option<PathBuf>,
    /// `%APPDATA%` (where npm puts global commands).
    pub app_data: Option<PathBuf>,
    pub local_app_data: Option<PathBuf>,
}

impl Places {
    /// This process's (Windows only; elsewhere none, so nothing is found).
    pub fn here() -> Self {
        if !cfg!(windows) {
            return Self::default();
        }
        let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
        Self {
            path: std::env::var_os("PATH")
                .map(|p| std::env::split_paths(&p).collect())
                .unwrap_or_default(),
            home: var("USERPROFILE"),
            app_data: var("APPDATA"),
            local_app_data: var("LOCALAPPDATA"),
        }
    }

    /// `PATH`, then the folders npm and the native installers use, which a
    /// tool installed after this process started is in although `PATH` is
    /// not yet.
    fn command_folders(&self) -> Vec<PathBuf> {
        let mut folders = self.path.clone();
        folders.extend(self.app_data.as_ref().map(|d| d.join("npm")));
        folders.extend(self.home.as_ref().map(|h| h.join(".local").join("bin")));
        let mut seen = Vec::new();
        folders.retain(|f| {
            let key = f.to_string_lossy().to_ascii_lowercase();
            let new = !seen.contains(&key);
            seen.push(key);
            new
        });
        folders
    }
}

/// A command line agent haskone knows.
struct Cli {
    id: &'static str,
    name: &'static str,
    maker: &'static str,
    command: &'static str,
    /// Its npm package, whose `package.json` has the version.
    package: Option<&'static str>,
    /// Its settings folder under the home folder.
    config: &'static str,
    openai_compatible: bool,
}

const CLIS: &[Cli] = &[
    Cli {
        id: "claude-code",
        name: "Claude Code",
        maker: "Anthropic",
        command: "claude",
        package: Some("@anthropic-ai/claude-code"),
        config: ".claude",
        openai_compatible: false,
    },
    Cli {
        id: "codex",
        name: "Codex CLI",
        maker: "OpenAI",
        command: "codex",
        package: Some("@openai/codex"),
        config: ".codex",
        openai_compatible: true,
    },
    Cli {
        id: "gemini-cli",
        name: "Gemini CLI",
        maker: "Google",
        command: "gemini",
        package: Some("@google/gemini-cli"),
        config: ".gemini",
        openai_compatible: false,
    },
    Cli {
        id: "copilot-cli",
        name: "GitHub Copilot CLI",
        maker: "GitHub",
        command: "copilot",
        package: Some("@github/copilot"),
        config: ".copilot",
        openai_compatible: false,
    },
    Cli {
        id: "qwen-code",
        name: "Qwen Code",
        maker: "Qwen",
        command: "qwen",
        package: Some("@qwen-code/qwen-code"),
        config: ".qwen",
        openai_compatible: true,
    },
    Cli {
        id: "opencode",
        name: "OpenCode",
        maker: "SST",
        command: "opencode",
        package: Some("opencode-ai"),
        config: ".config/opencode",
        openai_compatible: true,
    },
    Cli {
        id: "aider",
        name: "Aider",
        maker: "Aider",
        command: "aider",
        package: None,
        config: ".aider",
        openai_compatible: true,
    },
];

/// The file names a command may have on Windows, in the order `PATHEXT`
/// usually tries them.
const EXTENSIONS: &[&str] = &["exe", "cmd", "bat"];

/// The tools installed, command line agents first, in a fixed order.
pub fn installed(places: &Places) -> Vec<Tool> {
    let folders = places.command_folders();
    let mut found: Vec<Tool> = CLIS
        .iter()
        .filter_map(|cli| {
            let (path, version) = match find_command(&folders, cli.command) {
                Some(path) => {
                    let version = cli
                        .package
                        .and_then(|package| npm_version(&path, package))
                        .or_else(|| native_version(places, cli.id));
                    (path, version)
                }
                None => {
                    let (path, version) = in_editor(places, cli.id)?;
                    (path, Some(version))
                }
            };
            let config = places
                .home
                .as_ref()
                .map(|home| home.join(cli.config))
                .filter(|dir| dir.is_dir());
            Some(Tool {
                id: cli.id,
                name: cli.name,
                maker: cli.maker,
                kind: "cli",
                path,
                version,
                config,
                openai_compatible: cli.openai_compatible,
            })
        })
        .collect();
    found.extend(apps(places));
    found
}

/// The settings folder of a tool found, by its id: what the page may open.
pub fn config_folder(places: &Places, id: &str) -> Option<PathBuf> {
    installed(places)
        .into_iter()
        .find(|tool| tool.id == id)
        .and_then(|tool| tool.config)
}

fn find_command(folders: &[PathBuf], command: &str) -> Option<PathBuf> {
    folders.iter().find_map(|folder| {
        EXTENSIONS
            .iter()
            .map(|ext| folder.join(format!("{command}.{ext}")))
            .find(|path| path.is_file())
    })
}

/// The extensions that hold an agent's own program: the agent's id, the
/// extension's folder name before its version, and the program in it.
const EXTENSIONS_WITH_AGENT: &[(&str, &str, &str)] = &[
    (
        "claude-code",
        "anthropic.claude-code-",
        "resources/native-binary/claude.exe",
    ),
    ("codex", "openai.chatgpt-", "bin/windows-x86_64/codex.exe"),
];

/// The agent inside a code editor's extension, and its version; the newest
/// when several editors or versions hold one. VS Code and the editors made
/// from it keep extensions in `~/.<editor>/extensions`.
fn in_editor(places: &Places, id: &str) -> Option<(PathBuf, String)> {
    let (_, prefix, program) = EXTENSIONS_WITH_AGENT.iter().find(|e| e.0 == id)?;
    let numbers = |version: &str| -> Vec<u32> {
        version.split('.').map(|p| p.parse().unwrap_or(0)).collect()
    };
    fs::read_dir(places.home.as_ref()?)
        .ok()?
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with('.'))
        .filter_map(|editor| fs::read_dir(editor.path().join("extensions")).ok())
        .flat_map(|extensions| extensions.flatten())
        .filter_map(|extension| {
            let name = extension.file_name().into_string().ok()?;
            // `2.1.358-win32-x64`: the version, then the platform.
            let version = name.strip_prefix(prefix)?.split('-').next()?.to_owned();
            let path = extension.path().join(program);
            path.is_file().then_some((path, version))
        })
        .max_by_key(|(_, version)| numbers(version))
}

/// npm puts a global command's shim in its prefix folder and the package
/// in `node_modules` beside it.
fn npm_version(command: &Path, package: &str) -> Option<String> {
    let mut file = command.parent()?.join("node_modules");
    for part in package.split('/') {
        file.push(part);
    }
    let text = fs::read_to_string(file.join("package.json")).ok()?;
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    json.get("version")?.as_str().map(str::to_owned)
}

/// Claude Code's native installer keeps each version in a folder named
/// after it; the newest is the one in use.
fn native_version(places: &Places, id: &str) -> Option<String> {
    if id != "claude-code" {
        return None;
    }
    let versions = places.home.as_ref()?.join(".local/share/claude/versions");
    fs::read_dir(versions)
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.split('.').all(|p| p.parse::<u32>().is_ok()))
        .max_by_key(|name| {
            name.split('.')
                .map(|p| p.parse::<u32>().unwrap_or(0))
                .collect::<Vec<_>>()
        })
}

/// The desktop apps: Claude's installer puts it in `%LOCALAPPDATA%`; the
/// ChatGPT app is a Store package, found by its package folder.
fn apps(places: &Places) -> Vec<Tool> {
    let Some(local) = &places.local_app_data else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let claude = local.join("AnthropicClaude").join("claude.exe");
    if claude.is_file() {
        found.push(app("claude-desktop", "Claude", "Anthropic", claude));
    }
    let chatgpt = fs::read_dir(local.join("Packages")).ok().and_then(|dir| {
        dir.flatten().map(|entry| entry.path()).find(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("OpenAI.ChatGPT-Desktop_"))
        })
    });
    if let Some(package) = chatgpt {
        found.push(app("chatgpt-desktop", "ChatGPT", "OpenAI", package));
    }
    found
}

fn app(id: &'static str, name: &'static str, maker: &'static str, path: PathBuf) -> Tool {
    Tool {
        id,
        name,
        maker,
        kind: "app",
        path,
        version: None,
        config: None,
        openai_compatible: false,
    }
}

#[cfg(test)]
mod tests {
    use super::{Places, config_folder, installed};
    use std::fs;
    use std::path::{Path, PathBuf};

    fn scratch(name: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/tmp/ai-tools-tests")
            .join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn finds_tools_by_their_command_and_reads_npm_versions() {
        let dir = scratch("found");
        let bin = dir.join("bin");
        let npm = dir.join("roaming/npm");
        let home = dir.join("home");
        write(&bin.join("aider.exe"), "");
        write(&npm.join("codex.cmd"), "");
        write(
            &npm.join("node_modules/@openai/codex/package.json"),
            r#"{"name":"@openai/codex","version":"0.41.0"}"#,
        );
        write(&home.join(".local/bin/claude.exe"), "");
        fs::create_dir_all(home.join(".local/share/claude/versions/2.0.9")).unwrap();
        fs::create_dir_all(home.join(".local/share/claude/versions/2.0.14")).unwrap();
        fs::create_dir_all(home.join(".codex")).unwrap();
        // A file of the same name that is no command.
        write(&bin.join("gemini.txt"), "");
        let places = Places {
            path: vec![bin],
            home: Some(home.clone()),
            app_data: Some(dir.join("roaming")),
            local_app_data: Some(dir.join("local")),
        };
        let found = installed(&places);
        let ids: Vec<&str> = found.iter().map(|t| t.id).collect();
        assert_eq!(ids, ["claude-code", "codex", "aider"]);
        assert_eq!(found[0].version.as_deref(), Some("2.0.14"));
        assert_eq!(found[1].version.as_deref(), Some("0.41.0"));
        assert_eq!(found[1].config, Some(home.join(".codex")));
        assert!(found[1].openai_compatible);
        assert_eq!(found[2].version, None);
        assert_eq!(found[2].config, None);
        assert_eq!(config_folder(&places, "codex"), Some(home.join(".codex")));
        assert_eq!(config_folder(&places, "aider"), None);
        assert_eq!(config_folder(&places, "nothing"), None);
    }

    #[test]
    fn finds_the_newest_agent_inside_an_editors_extension() {
        let dir = scratch("editors");
        let claude = "resources/native-binary/claude.exe";
        for folder in [
            ".vscode/extensions/anthropic.claude-code-2.1.9-win32-x64",
            ".contoso-ide/extensions/anthropic.claude-code-2.1.10-win32-x64",
        ] {
            write(&dir.join(folder).join(claude), "");
        }
        // An update still downloading, and a folder that is no editor's.
        let half = dir.join(".vscode/extensions/anthropic.claude-code-2.1.11-win32-x64");
        fs::create_dir_all(half).unwrap();
        write(
            &dir.join("extensions/openai.chatgpt-1.0.0/bin/windows-x86_64/codex.exe"),
            "",
        );
        let places = Places {
            home: Some(dir.clone()),
            ..Places::default()
        };
        let found = installed(&places);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "claude-code");
        assert_eq!(found[0].version.as_deref(), Some("2.1.10"));
        assert!(found[0].path.starts_with(dir.join(".contoso-ide")));
        // A command on PATH comes first.
        write(&dir.join("bin/claude.exe"), "");
        let places = Places {
            path: vec![dir.join("bin")],
            ..places
        };
        assert_eq!(installed(&places)[0].path, dir.join("bin/claude.exe"));
    }

    #[test]
    fn finds_the_desktop_apps() {
        let dir = scratch("apps");
        let local = dir.join("local");
        write(&local.join("AnthropicClaude/claude.exe"), "");
        fs::create_dir_all(local.join("Packages/OpenAI.ChatGPT-Desktop_2p2nqsd0c76g0")).unwrap();
        let places = Places {
            local_app_data: Some(local),
            ..Places::default()
        };
        let found = installed(&places);
        let ids: Vec<&str> = found.iter().map(|t| t.id).collect();
        assert_eq!(ids, ["claude-desktop", "chatgpt-desktop"]);
        assert!(found.iter().all(|t| t.kind == "app"));
    }
}
