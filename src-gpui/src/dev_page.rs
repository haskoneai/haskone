//! What the Localhost page and the host send each other: the requests
//! `app_command` carries, and the view it gets back. Plain data, kept apart
//! from `commands` (which carries the requests out) so `app_command` and
//! `commands` need not use each other's types.

use std::path::PathBuf;
use std::sync::Arc;

use haskone_core::part::Part;
use serde::{Deserialize, Serialize};

/// What the dev stack page shows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevStackView {
    /// The stack folder.
    pub root: String,
    /// Whether the folder has its settings file yet: Start creates it.
    pub set_up: bool,
    /// Whether the command line was found beside the app.
    pub cli_found: bool,
    pub running: bool,
    /// A start is under way: its helper runs, the supervisor not yet.
    pub starting: bool,
    /// Whether a stop was asked for and the supervisor still runs.
    pub stopping: bool,
    /// The same for the AI servers, which start and stop by themselves.
    pub ai_running: bool,
    pub ai_starting: bool,
    pub ai_stopping: bool,
    /// Their last start ended before they ran.
    pub ai_failed: bool,
    /// The servers of both; `DevServer::part` tells them apart.
    pub servers: Vec<DevServer>,
    /// Today's requests and the sizes (`commands::dev_figures`); none until
    /// the first look, which runs in the background.
    pub figures: Option<DevFigures>,
    pub sites: Vec<DevSite>,
    /// Asked for separately (`diagnose`): none until then.
    pub findings: Option<Vec<DevFinding>>,
    /// Why the settings cannot be read, when they cannot.
    pub problem: Option<String>,
    /// The database server installed: `mariadb`, `mysql` or empty.
    pub database: String,
    /// Each catalog server's versions (`commands::dev_versions`); none
    /// until the stack is set up.
    pub services: Vec<DevService>,
    /// The code editors found to open sites in, haskone Studio first
    /// when it is installed (`haskone_core::editors`).
    pub editors: Vec<DevEditor>,
    /// The Studio being downloaded, or why the last download failed.
    pub studio_install: Option<DevInstall>,
    /// The ports and sites folder (`haskone_core::settings`); none until
    /// the stack is set up.
    pub settings: Option<DevSettings>,
    /// Before the first setup: the Laragon and XAMPP folders found, which
    /// a stack can be set up from.
    pub found: Vec<DevFound>,
    /// The AI gateways answering on this computer (`haskone_core::ai`);
    /// none until the first look, which runs in the background.
    pub ai: Option<Vec<DevGateway>>,
    /// The AI coding tools and assistant apps installed on this computer
    /// (`haskone_core::ai_tools`); none until the first look.
    pub ai_tools: Option<Vec<DevAiTool>>,
    /// The other apps that run models, open or not, and the models they
    /// keep (`haskone_core::local_runners`).
    pub ai_runners: Vec<DevAiRunner>,
    /// A local model being downloaded, or the last download's end, until
    /// the next one starts (`commands::dev_ai_models`).
    pub ai_pull: Option<DevPull>,
    /// The last search for models on Hugging Face; none before the first.
    pub ai_search: Option<DevModelSearch>,
    /// All AI is paused (`haskone_core::ai_pause`).
    pub ai_paused: bool,
    /// Whether the hosts file lists every project's `.test` name; none
    /// before setup, without projects, or when the file cannot be read.
    pub test_names: Option<bool>,
    /// Whether this Windows user trusts the stack's certificate authority;
    /// none while HTTPS is off or before the authority is made (the
    /// server's first start with HTTPS on makes it).
    pub https_trusted: Option<bool>,
}

impl DevServer {
    pub fn part(&self) -> Part {
        Part::of(&self.name)
    }
}

impl DevStackView {
    /// The servers of one part.
    pub fn servers_of(&self, part: Part) -> impl Iterator<Item = &DevServer> {
        self.servers.iter().filter(move |s| s.part() == part)
    }

    /// Whether there are AI servers to start: installed and on.
    pub fn has_ai(&self) -> bool {
        self.cli_found && self.servers_of(Part::Ai).next().is_some()
    }

    /// What the server or worker pool `name` runs, as its maker writes it,
    /// and its version (empty when not known): `php-1` is PHP 8.4.29. None
    /// for one with no name of its own, such as a project's worker.
    pub fn software_of(&self, name: &str) -> Option<(String, String)> {
        if let Some(known) = haskone_core::ai_programs::server(name) {
            let name = if name == haskone_core::freellmapi::PROGRAM {
                haskone_core::catalog::ai_router_name()
            } else {
                known.name.to_owned()
            };
            return Some((name, String::new()));
        }
        let id = match name {
            "database" => self.database.as_str(),
            name if name.starts_with("php") => "php",
            name => name,
        };
        let service = self.services.iter().find(|s| s.id == id)?;
        // A pool a project asked for says its version itself: php-8.3-1.
        let own = name
            .strip_prefix("php-")
            .map(|rest| rest.split('-').next().unwrap_or(rest))
            .filter(|version| version.contains('.'));
        let version = own.map(str::to_owned).unwrap_or_else(|| {
            let used = service.versions.iter().find(|v| v.state == "inUse");
            used.map(|v| v.name.clone()).unwrap_or_default()
        });
        Some((service.name.clone(), version))
    }
}

pub use haskone_core::figures::Figures as DevFigures;

/// An app that runs AI models, or the folder one left its models in.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevAiRunner {
    /// What `DevStackTarget::Runner` names it by.
    pub id: String,
    pub name: String,
    /// Its program is here, so it can be opened.
    pub installed: bool,
    pub models: Vec<DevKeptModel>,
}

/// A model another app keeps.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevKeptModel {
    pub name: String,
    pub size: u64,
}

/// An AI tool installed on this computer.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevAiTool {
    /// What `DevStackTarget::ToolSettings` names it by.
    pub id: String,
    pub name: String,
    /// Who makes it (`Anthropic`, `OpenAI`, …).
    pub maker: String,
    /// `cli` or `app`.
    pub kind: String,
    pub version: Option<String>,
    /// It has a settings folder the page can open.
    pub has_settings: bool,
    /// It takes an OpenAI-compatible base address in its settings.
    pub openai_compatible: bool,
    /// haskone can point its settings at the AI router
    /// (`haskone_core::ai_connect`).
    pub connectable: bool,
    /// Its settings point at the AI router that runs now.
    pub connected: bool,
}

/// An AI gateway that answered on 127.0.0.1.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevGateway {
    /// `freellmapi`, `ollama` or `lmstudio`.
    pub id: String,
    pub name: String,
    /// The project it is built on, when the name is the product's own.
    pub based_on: Option<String>,
    pub port: u16,
    /// The OpenAI-compatible base address apps point at.
    pub api: String,
    /// Its own page in the browser, when it has one.
    pub dashboard: Option<String>,
    pub version: Option<String>,
    /// How many models it offers, when it says without a key.
    pub models: Option<usize>,
    /// Routes between providers rather than running models.
    pub router: bool,
    /// A local runner served through the router as well
    /// (`haskone_core::ai_link`): shown inside the router's card.
    pub linked: bool,
    /// llama.cpp's downloaded models (`haskone_core::llamacpp`).
    pub local_models: Vec<DevLocalModel>,
}

pub use haskone_core::ai_chats::{FoundChats, SavedChat};
pub use haskone_core::ai_router::{
    ModelKind, RouterChange, RouterKey, RouterLook, RouterModel, RouterProvider,
};
pub use haskone_core::ai_usage::{UsageReport, UsageShare};
pub use haskone_core::share::client::{ShareApp, ShareChange, ShareKey, ShareLook, ShareMade};

/// Sharing with the network as the Routing page shows it
/// (`commands::dev_share`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevShare {
    /// None when the gateway does not answer.
    pub look: Option<ShareLook>,
    /// The key just made, until the page is done with it.
    pub made: Option<ShareMade>,
}

/// The AI router as the Models, Keys, Usage and Chat tabs show it
/// (`commands::dev_ai_router`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevAiRouter {
    /// None before the first look, or when it does not answer.
    pub look: Option<RouterLook>,
    /// Over the span asked for; none until it was read.
    pub usage: Option<UsageReport>,
    /// The last look got no answer.
    pub failed: bool,
    pub chat: DevAiChat,
    /// The saved chats, the latest first.
    pub chats: Vec<SavedChat>,
    /// What the last search of them found; none while none is asked for.
    pub found: Option<FoundChats>,
}

/// The conversation on hask's page, as it is written; the AI router keeps
/// it (`haskone_core::ai_chats`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevAiChat {
    pub said: Vec<DevAiSaid>,
    /// The last answer is still being written.
    pub running: bool,
    /// The saved chat it is; none before it was saved.
    pub id: Option<u64>,
    /// The last try to save it failed.
    pub unsaved: bool,
    /// The files that go with the next question.
    pub attached: Vec<DevAiFile>,
    /// Files being read for it.
    pub reading: bool,
}

/// A file attached to the next question.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevAiFile {
    pub name: String,
    /// The picture, small, as a data URL; empty: a text.
    pub picture: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevAiSaid {
    pub user: bool,
    pub text: String,
    /// The model that answered.
    pub model: String,
    pub error: String,
    /// The names of the text files in the question.
    pub files: Vec<String>,
    /// Its pictures, small, as data URLs; empty: not read yet, or gone.
    pub pictures: Vec<String>,
    /// For the host alone.
    #[serde(skip)]
    pub whole: DevAiWhole,
}

/// A question with files as it is saved and sent.
#[derive(Clone, Default, PartialEq)]
pub struct DevAiWhole {
    /// The text with the files in it; none: only what was typed.
    pub text: Option<Arc<str>>,
    pub pictures: Vec<Arc<str>>,
}

/// It holds what the files say.
impl std::fmt::Debug for DevAiWhole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DevAiWhole")
    }
}

/// What to do with the conversation. Not `Debug`: it carries the question.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "do")]
pub enum DevChatStep {
    /// To `model`, or empty: the router picks.
    Send {
        model: String,
        text: String,
    },
    /// The last question again, in place of its answer.
    Retry {
        model: String,
    },
    /// Files for the next question.
    Attach {
        paths: Vec<PathBuf>,
    },
    /// A picture from the clipboard for it.
    Paste {
        picture: Vec<u8>,
    },
    /// Takes the file at this place away again.
    Detach {
        at: usize,
    },
    Stop,
    /// A new chat; the one shown stays saved.
    Clear,
    /// A saved chat, to read or go on with.
    Open {
        id: u64,
    },
    /// A copy of the conversation up to the answer at this place, to go on
    /// with in its stead; the conversation itself stays as it is.
    Branch {
        at: usize,
    },
    /// Deletes a saved chat.
    Remove {
        id: u64,
    },
    /// Looks for words in the saved chats; empty: no search any more.
    Find {
        words: String,
    },
}

/// Chats as files (`commands::dev_ai_files`).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DevChatFile {
    /// The saved chat `id`, or all of them.
    Export {
        id: Option<u64>,
        form: haskone_core::chat_files::Form,
        path: PathBuf,
    },
    Import {
        path: PathBuf,
    },
}

/// What AI does on this computer (`commands::dev_ai_activity`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevAiActivity {
    pub talks: Vec<DevAiTalk>,
    /// The latest first.
    pub sessions: Vec<DevAiSession>,
    /// The router's count of the last seven days, the most used model
    /// first; none while it does not answer.
    pub usage: Option<Vec<DevAiUse>>,
}

/// A program's connections to an AI service.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevAiTalk {
    pub pid: u32,
    pub service: String,
    pub logo: Option<String>,
    pub connections: usize,
}

/// A coding agent's session: when, where and with which model.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevAiSession {
    /// `claude-code` or `codex`.
    pub agent: String,
    pub project: String,
    pub model: Option<String>,
    /// Milliseconds since 1970.
    pub started: i64,
    pub last: i64,
    /// Over the whole session; none while its files are still being read.
    pub tokens: Option<DevAiTokens>,
    /// In the days the sessions are listed for.
    pub tokens_lately: Option<DevAiTokens>,
}

/// Tokens a coding agent used (`haskone_core::ai_tokens`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevAiTokens {
    pub input: u64,
    pub output: u64,
    /// Read again from the provider's cache.
    pub cached: u64,
    pub answers: u64,
}

/// A model's use through the AI router.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevAiUse {
    pub model: String,
    pub provider: String,
    pub requests: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
}

/// A model downloaded into llama.cpp.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevLocalModel {
    /// As Hugging Face names it, with the quant (`user/repo:Q4_K_M`).
    pub name: String,
    pub size: u64,
    /// In memory now, answering at once.
    pub loaded: bool,
    /// On its way into memory.
    pub loading: bool,
    /// Its last load failed.
    pub failed: bool,
    /// A file of the user's own folder (`Stack::own_models`), which only
    /// the user removes.
    pub own: bool,
}

/// What to do with a local model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DevModelChange {
    Download,
    /// Stop its download and drop what was fetched.
    Cancel,
    Remove,
    /// Into memory, so the first question is answered at once.
    Load,
    /// Out of memory.
    Unload,
}

/// A search for models on Hugging Face (`haskone_core::model_library`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevModelSearch {
    pub query: String,
    pub running: bool,
    /// Hugging Face did not answer.
    pub failed: bool,
    pub models: Vec<DevModelFound>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevModelFound {
    pub name: String,
    /// About; 0 when not known.
    pub size: u64,
    pub downloads: u64,
}

/// A model download into llama.cpp.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevPull {
    pub name: String,
    pub done: u64,
    pub total: Option<u64>,
    /// Ended, well or not.
    pub finished: bool,
    pub error: Option<String>,
}

/// Another local stack on this machine (`haskone_core::elsewhere`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevFound {
    /// `laragon` or `xampp`.
    pub kind: String,
    pub folder: String,
}

/// The settings the page changes through `haskone-dev set`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevSettings {
    pub http_port: u16,
    /// None: HTTPS is off.
    pub https_port: Option<u16>,
    pub database_port: u16,
    /// The sites folder in full.
    pub www: String,
    /// The sites' local domain besides `.localhost` (`test` by default).
    pub domain: String,
}

/// A code editor a site can be opened in.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevEditor {
    /// What `haskone-dev open --in` takes: `studio`, `vscode`, ….
    pub id: String,
    /// Its own name (`VS Code`); haskone Studio's is the UI's to give.
    pub name: String,
}

/// A server of the stack.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevServer {
    pub name: String,
    /// `starting`, `running`, `restarting`, `stopping`, `stopped` or `failed`.
    pub state: String,
    pub reason: Option<String>,
    pub pid: Option<u32>,
    pub port: Option<u16>,
    pub restarts: u32,
}

/// A site: a folder in `www/`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevSite {
    pub name: String,
    pub folder: String,
    /// The address that works without changing the system: `.localhost`.
    pub address: String,
    /// The `.test` address, which needs the hosts file.
    pub test_address: String,
    /// The PHP version the site asks for; empty for the stack's own.
    pub php: String,
    /// The installed PHP version that request finds, as the versions list
    /// names it (`DevVersion::name`); empty for the stack's own, or when
    /// what it asks for is not installed in `bin/php/`.
    pub php_version: String,
    /// The site asks for a PHP that no start would find.
    pub php_missing: bool,
    /// What the site is built with, as a logo name
    /// (`haskone_core::frameworks::detect`); empty when unknown.
    pub framework: String,
    /// The port of a site served as a Node app (`haskone_core::apps`); 0:
    /// served from its folder.
    pub app_port: u16,
    /// The command that runs it with the stack; empty: only proxied.
    pub app_command: String,
    /// The folder looks like a Node app, so the card offers to run it.
    pub app_detected: bool,
    /// When the site last changed, in seconds since 1970: the newest of its
    /// folder and the entries right inside it (`commands::dev_stack`); 0
    /// when unknown. The Welcome page lists the most recent.
    pub changed: u64,
    /// Its address for other devices while it is shared on the network
    /// (`haskone_core::share::apps`); empty while it is not.
    pub shared: String,
}

/// One finding of the diagnosis, as `haskone-dev diagnose --json` gives it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevFinding {
    pub summary: String,
    pub details: Vec<String>,
    pub actions: Vec<DevAction>,
}

/// What can be done about a finding.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevAction {
    /// The number `diagnose --fix` takes.
    pub number: usize,
    /// `endProcess`, `usePort`, `stopService`, `readLog`, `manual`,
    /// `install` or `trust`.
    pub kind: String,
    /// What it stops or changes, as the confirmation quotes it.
    pub text: String,
    /// Whether the app can carry it out; the others say what to do.
    pub runs: bool,
    /// For `install`, the catalog id of the server to install.
    pub service: String,
}

/// A catalog server and its versions, newest first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevService {
    /// The catalog id (`php`, `apache`, `nginx`, `mariadb`), which the
    /// command line takes.
    pub id: String,
    pub name: String,
    /// Whether the stack runs this server at all (its section is on).
    pub enabled: bool,
    pub versions: Vec<DevVersion>,
    /// The install it runs when that lies outside the stack's `bin/` (a
    /// Laragon folder): its path, shown instead of a version.
    pub elsewhere: String,
    /// An install under way, or the last one that failed.
    pub installing: Option<DevInstall>,
}

/// One version of a server.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevVersion {
    /// What names it to the command line: the catalog version, or the
    /// install folder's name for one the catalog does not list.
    pub name: String,
    /// `inUse`, `installed`, `available` or `notForThisSystem`.
    pub state: String,
}

/// An install the command line is doing, from its progress file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevInstall {
    pub version: String,
    pub done: u64,
    pub total: Option<u64>,
    /// Why it failed; none while it runs.
    pub error: Option<String>,
}

/// What a site button opens.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "value")]
pub enum DevStackTarget {
    /// A site's address in the browser.
    Address(String),
    /// A site's folder, or the stack's own (`None`).
    Folder(Option<String>),
    /// The projects folder (`www`, or where the settings put it).
    Projects,
    /// A site in haskone Studio (Gui, github.com/brijr/gui), by its name.
    Gui(String),
    /// Downloads the Studio, then opens the site in it, by its name.
    GetStudio(String),
    /// A site's folder in a code editor (`DevEditor::id`).
    Editor { site: String, editor: String },
    /// The stack's logs folder.
    Logs,
    /// An AI tool's settings folder (`DevAiTool::id`).
    ToolSettings(String),
    /// An installed app that runs models (`DevAiRunner::id`).
    Runner(String),
}

/// What the page may ask the command line to do with a version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DevVersionAction {
    /// Download, check and unpack it: in the background, as it can take
    /// minutes; the page follows its progress file.
    Install,
    /// Run it from the next start.
    Use,
    /// Delete it from `bin/`; the command line refuses the one in use and
    /// any while the stack runs.
    Remove,
}
