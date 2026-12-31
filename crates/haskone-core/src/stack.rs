//! The local stack: Apache, PHP workers and a MariaDB or MySQL server, set up
//! from `haskone.toml` in the stack's root folder (milestone M1 of
//! docs/project/phase-1-plan.md).
//!
//! ```text
//! <root>/
//!   haskone.toml   ports, worker count, where each server is installed
//!   bin/<service>/<version>/   installed servers (the newest is used by default)
//!   etc/            configuration generated on every start
//!   data/<flavor>/  the database's data folder, created on first start
//!   logs/           one log per program, plus the servers' own logs
//!   run/            process ids and the stack's status
//!   tmp/            PHP uploads and sessions
//!   www/            the sites
//! ```

use crate::CLI;
use std::collections::BTreeMap;
use std::fs;
use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use haskone_platform::Platform;
use serde::Deserialize;

use crate::catalog::compare_versions;
use crate::certs::{Authority, SiteCert};
use crate::diagnosis::{self, Action, Finding};
use crate::part::Part;
use crate::sites::{self, Site, Skipped};
use crate::supervisor::{Program, StopCommand};
use crate::templates::{self, Flavor, Pool};
use crate::workers::{self, Worker};
use crate::{apps, frameworks, landing, tools};

pub use crate::CONFIG_FILE;
/// The names the settings file had under earlier product names: Yankhara
/// until 2026-12-24, and haskone for a brand built from it.
const EARLIER_CONFIG_FILES: [&str; 2] = ["yankhara.toml", "haskone.toml"];

/// Renames a settings file left under an earlier name (`yankhara.toml`) to
/// `CONFIG_FILE` in `root`, when there is none of that name yet. Best
/// effort: a file that cannot be renamed stays, and the stack reads as not
/// set up.
pub fn adopt_earlier_config(root: &Path) {
    let current = root.join(CONFIG_FILE);
    if current.exists() {
        return;
    }
    for earlier in EARLIER_CONFIG_FILES
        .iter()
        .filter(|name| **name != CONFIG_FILE)
    {
        let earlier = root.join(earlier);
        if earlier.is_file() && fs::rename(&earlier, &current).is_ok() {
            return;
        }
    }
}

/// Whether `root` holds a stack's settings file (after adopting an earlier
/// one).
pub fn has_config(root: &Path) -> bool {
    adopt_earlier_config(root);
    root.join(CONFIG_FILE).is_file()
}

/// The section of Portable AI Studio, which the stack ran until 2026-12-25.
/// Its other settings are ignored; `home` still tells where its models are.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RetiredStudio {
    pub home: String,
}

/// The contents of `haskone.toml`. Every field has a default, so an empty
/// file is a valid configuration.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// The sites folder, relative to the root unless absolute.
    pub www: PathBuf,
    /// The local domain the sites get besides `.localhost`: `test`,
    /// `internal` or `home.arpa` (`sites::DOMAINS`).
    pub domain: String,
    pub apache: Apache,
    pub nginx: Nginx,
    pub php: Php,
    pub database: Database,
    /// Per-site settings, by site name: `[sites.shop] php = "8.3"`.
    pub sites: BTreeMap<String, SiteSettings>,
    pub workers: Vec<Worker>,
    /// `[studio]`, or `[gui]` as files written before the rename say.
    #[serde(alias = "studio")]
    pub gui: GuiSettings,
    /// Code editors to open sites in, by id: `[editors.vscode] exe = "..."`
    /// moves a known one, and an unknown id with a `name` adds one.
    pub editors: BTreeMap<String, crate::editors::EditorSettings>,
    /// `[ai]`: the AI router, run while it is installed (`[freellmapi]` in
    /// files written before 2026-12-25).
    #[serde(rename = "ai", alias = "freellmapi")]
    pub freellmapi: crate::freellmapi::Settings,
    /// `[ai_studio]`: read only so that settings files from before
    /// 2026-12-25 still load.
    pub ai_studio: RetiredStudio,
    /// `[llamacpp]`: haskone AI's local models, run while it is installed.
    pub llamacpp: crate::llamacpp::Settings,
}

/// `[studio]` (or `[gui]`): haskone Studio, the Gui app
/// (github.com/brijr/gui) that `haskone-dev studio <site>` opens a site in.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GuiSettings {
    /// Its program; empty: its usual install folder.
    pub exe: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            www: "www".into(),
            domain: sites::DEFAULT_DOMAIN.into(),
            apache: Apache::default(),
            nginx: Nginx::default(),
            php: Php::default(),
            database: Database::default(),
            sites: BTreeMap::new(),
            workers: Vec::new(),
            gui: GuiSettings::default(),
            editors: BTreeMap::new(),
            freellmapi: crate::freellmapi::Settings::default(),
            ai_studio: RetiredStudio::default(),
            llamacpp: crate::llamacpp::Settings::default(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SiteSettings {
    /// The site's PHP: a version (`8.3` takes the newest installed 8.3.x)
    /// or an install folder. Empty: the `[php]` one.
    pub php: String,
    /// A Node app's port: the web server proxies the site's addresses to
    /// it (`crate::apps`). 0: the site is served from its folder.
    pub port: u16,
    /// What runs the app, in the site's folder, with `PORT` set and
    /// `{port}` replaced. Empty: the app is started some other way.
    pub command: String,
}

/// A web server section. Apache is on by default and Nginx is off; both
/// may run at once on different ports.
macro_rules! web_section {
    ($name:ident, $on:literal) => {
        #[derive(Debug, Clone, Deserialize)]
        #[serde(default, deny_unknown_fields)]
        pub struct $name {
            pub enabled: bool,
            /// The install folder. Empty: the newest folder in `bin/<service>/`.
            pub home: PathBuf,
            pub port: u16,
            /// 0 turns HTTPS off.
            pub https_port: u16,
        }

        impl Default for $name {
            fn default() -> Self {
                Self {
                    enabled: $on,
                    home: PathBuf::new(),
                    port: 80,
                    https_port: 443,
                }
            }
        }

        impl $name {
            pub fn https(&self) -> Option<u16> {
                (self.https_port != 0).then_some(self.https_port)
            }
        }
    };
}

web_section!(Apache, true);
web_section!(Nginx, false);

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Database {
    pub enabled: bool,
    /// The install folder. Empty: the newest folder in `bin/database/`.
    pub home: PathBuf,
    pub port: u16,
    /// The data folder. Empty: `data/<mariadb|mysql>` in the stack.
    pub data: PathBuf,
}

impl Default for Database {
    fn default() -> Self {
        Self {
            enabled: true,
            home: PathBuf::new(),
            port: 3306,
            data: PathBuf::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Php {
    pub enabled: bool,
    pub home: PathBuf,
    /// The first worker's FastCGI port; the others follow.
    pub port: u16,
    /// How many `php-cgi` processes share the requests.
    pub workers: u16,
}

impl Default for Php {
    fn default() -> Self {
        Self {
            enabled: true,
            home: PathBuf::new(),
            port: 9100,
            workers: 4,
        }
    }
}

/// The defaults, explained: `{product}` and `{cli}` stand for the brand's
/// name and command line, which `sample_config` fills in.
pub const SAMPLE_CONFIG: &str = r#"# {product} stack settings. Folders are relative to this file.
# Leave `home` empty to use the newest version in bin/<service>/, or point
# it at an existing install, for example a Laragon folder's bin/apache/<version>.

www = "www"
# The sites' local domain besides .localhost: test, internal or home.arpa.
domain = "test"

[apache]
port = 80
# 0 turns HTTPS off.
https_port = 443
home = ""

# Nginx instead of (or next to) Apache: set enabled = true here and
# enabled = false under [apache], or give it other ports.
[nginx]
enabled = false
port = 80
https_port = 443
home = ""

[php]
# FastCGI port of the first worker; each further worker uses the next port.
port = 9100
workers = 4
home = ""

[database]
# MariaDB or MySQL: the folder decides.
port = 3306
home = ""
# The data folder; empty: data/<mariadb|mysql> in this folder.
data = ""

[ai]
# The AI router (install it from the catalog): runs with the stack while
# installed, on 127.0.0.1 only.
enabled = true
port = 31415

[llamacpp]
# llama.cpp, for models that run on this computer (install it from the
# catalog): runs with the stack while installed, on 127.0.0.1 only, with its
# GGUF models in data/models. models_max: how many are loaded at once.
enabled = true
port = 31417
models_max = 1
# A folder of GGUF files you already have, listed besides the downloaded
# ones. Empty: none.
models_dir = ""

# A site's own PHP: a version installed in bin/php/ (8.3 takes the newest
# 8.3.x) or an install folder. The other sites use [php].
# [sites.shop]
# php = "8.3"

# Background commands started with the stack and restarted when they end,
# such as queue workers. Logs: logs/worker-<name>.log.
# [[workers]]
# name = "shop-queue"
# site = "shop"              # starts in the site's folder, with its PHP on PATH
# command = "php artisan queue:work"
# env = { APP_ENV = "local" }

# {product} Studio (Gui, github.com/brijr/gui), which `{cli} studio <site>`
# opens a site in.
# [studio]
# exe = ""                   # empty: its usual install folder

# Code editors for `{cli} open <site> --in <editor>` and the app's
# Open in... button. VS Code, Cursor, Windsurf, Antigravity, VSCodium, Zed,
# PhpStorm, Sublime Text and Notepad++ are found where their installers put
# them.
# [editors.vscode]
# exe = "D:/Tools/VSCode/Code.exe"   # another place for a known one
# [editors.fleet]
# name = "Fleet"                     # one {product} does not know
# exe = "D:/Tools/Fleet/Fleet.exe"
"#;

/// The text `init` writes: `SAMPLE_CONFIG` with the brand filled in.
pub fn sample_config() -> String {
    SAMPLE_CONFIG
        .replace("{product}", haskone_brand::PRODUCT_NAME)
        .replace("{cli}", crate::CLI)
}

/// A problem that keeps the stack from starting, with what to do about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub message: String,
    /// The diagnosis behind the message, when there is one: its evidence
    /// and the actions a screen can offer.
    pub finding: Option<Finding>,
}

impl Problem {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            finding: None,
        }
    }

    fn found(finding: Finding) -> Self {
        Self {
            message: finding.summary.clone(),
            finding: Some(finding),
        }
    }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

pub struct Stack {
    pub root: PathBuf,
    pub config: Config,
    /// Names the certificate authority and the hosts-file block ("haskone").
    pub owner: String,
}

impl Stack {
    /// Reads `<root>/haskone.toml`; a missing file means the defaults.
    pub fn load(root: &Path) -> Result<Self, Problem> {
        adopt_earlier_config(root);
        let path = root.join(CONFIG_FILE);
        let config = match fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text)
                .map_err(|e| Problem::new(format!("{} is not valid: {e}", path.display())))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config::default(),
            Err(e) => return Err(Problem::new(format!("cannot read {}: {e}", path.display()))),
        };
        if !sites::valid_domain(&config.domain) {
            return Err(Problem::new(format!(
                "domain = {:?} in {} is not one of {}",
                config.domain,
                path.display(),
                sites::DOMAINS.join(", ")
            )));
        }
        if config.php.workers == 0 || config.php.workers > 32 {
            return Err(Problem::new("[php] workers must be between 1 and 32"));
        }
        if let Some(problem) = workers::check(&config.workers).into_iter().next() {
            return Err(Problem::new(format!("{problem} in {}", path.display())));
        }
        Ok(Self {
            root: root.to_path_buf(),
            config,
            owner: haskone_brand::PRODUCT_NAME.into(),
        })
    }

    /// The sites in `www/`, and the folders that cannot be sites; then
    /// phpMyAdmin, once installed, as the site `phpmyadmin` (unless `www/`
    /// has a folder of that name, which wins).
    pub fn sites(&self) -> (Vec<Site>, Vec<Skipped>) {
        let (mut sites, skipped) = sites::discover(&self.www());
        if self.config.php.enabled
            && !sites.iter().any(|s| s.name == tools::PHPMYADMIN)
            && let Some(home) = tools::phpmyadmin(&self.path("bin"))
        {
            sites.push(Site {
                name: tools::PHPMYADMIN.to_owned(),
                folder: home.clone(),
                root: home,
            });
        }
        (sites, skipped)
    }

    /// Writes the landing page again with the projects `www/` holds now:
    /// `start` calls it when a project folder comes or goes while the stack
    /// runs. Best effort, as at start.
    pub fn refresh_landing(&self) {
        let ok = |slot: Option<Result<Install, Problem>>| slot.and_then(Result::ok);
        let apache = ok(self
            .config
            .apache
            .enabled
            .then(|| self.install("apache", &self.config.apache.home, &["bin/httpd"])));
        let nginx = ok(self
            .config
            .nginx
            .enabled
            .then(|| self.install("nginx", &self.config.nginx.home, &["nginx"])));
        let php: Vec<Install> = self
            .pools()
            .iter()
            .filter_map(|pool| self.php_install(&pool.wanted).ok())
            .collect();
        let database = ok(self.config.database.enabled.then(|| {
            self.install(
                "database",
                &self.config.database.home,
                &["bin/mariadbd", "bin/mysqld"],
            )
        }));
        let (sites, _) = self.sites();
        let _ = self.write_landing(&sites, &apache, &nginx, &php, &database);
    }

    /// The names of the project folders in `www/`, which the landing page
    /// lists; `start` watches them to keep the page current.
    pub fn project_names(&self) -> Vec<String> {
        let www = self.www();
        let (sites, _) = self.sites();
        sites
            .into_iter()
            .filter(|s| s.folder.starts_with(&www))
            .map(|s| s.name)
            .collect()
    }

    /// The builds that can be shared on the network (`share::apps`): those
    /// in `www/`. phpMyAdmin is not one, it opens every database.
    pub fn shareable(&self) -> Vec<crate::share::apps::Build> {
        let www = self.www();
        let (sites, _) = self.sites();
        sites
            .into_iter()
            .filter(|s| s.folder.starts_with(&www) && s.name != tools::PHPMYADMIN)
            .map(|s| crate::share::apps::Build {
                kind: frameworks::detect(&s.folder),
                name: s.name,
            })
            .collect()
    }

    /// The web server a shared build is asked from.
    pub fn shared_web(&self) -> Option<crate::share::apps::Web> {
        let (http, https) = self.web_ports()?;
        Some(crate::share::apps::Web {
            http,
            https,
            domain: self.domain().to_owned(),
        })
    }

    /// Writes the landing page for `http://localhost/` and gives its
    /// folder; none when it cannot be written (localhost then lists www/).
    fn write_landing(
        &self,
        sites: &[Site],
        apache: &Option<Install>,
        nginx: &Option<Install>,
        php: &[Install],
        database: &Option<Install>,
    ) -> Option<PathBuf> {
        let (http, https) = self.web_ports()?;
        let version = |install: &Install| {
            let folder = install
                .home
                .file_name()
                .map(|n| n.to_string_lossy().into_owned());
            folder
                .as_deref()
                .and_then(|name| name.rsplit('-').next())
                .filter(|v| v.starts_with(|c: char| c.is_ascii_digit()))
                .unwrap_or("")
                .to_owned()
        };
        let mut servers = Vec::new();
        for (name, install) in [("Apache", apache), ("Nginx", nginx)] {
            if let Some(install) = install {
                servers.push((name.to_owned(), version(install)));
            }
        }
        for install in php {
            servers.push(("PHP".to_owned(), version(install)));
        }
        if let Some(install) = database {
            let name = match self.database_data(install).0.id() {
                "mysql" => "MySQL",
                _ => "MariaDB",
            };
            servers.push((name.to_owned(), version(install)));
        }
        servers.dedup();
        let tools = sites
            .iter()
            .filter(|s| s.name == tools::PHPMYADMIN && !s.folder.starts_with(self.www()))
            .map(|s| ("phpMyAdmin", s.name.clone()))
            .collect();
        let projects: Vec<landing::Project> = sites
            .iter()
            .filter(|s| s.folder.starts_with(self.www()))
            .map(|s| landing::Project {
                name: s.name.clone(),
                kind: frameworks::detect(&s.folder),
                folder: s.folder.display().to_string(),
            })
            .collect();
        let www = self.www();
        let page = landing::page(&landing::Landing {
            http,
            https,
            servers,
            projects: &projects,
            tools,
            www: &www,
            database: match database.as_ref().map(|d| self.database_data(d).0.id()) {
                Some("mysql") => "mysql",
                _ => "mariadb",
            },
            domain: self.domain(),
        });
        let folder = self.path("etc/landing");
        fs::create_dir_all(&folder).ok()?;
        fs::write(folder.join("index.html"), page).ok()?;
        Some(folder)
    }

    /// phpMyAdmin's settings (the database's port) and the `bin\\php.cmd`
    /// and `bin\\composer.cmd` command files, written for the tools that are
    /// installed. Best effort: a tool that cannot be set up does not keep
    /// the servers from starting.
    pub fn write_tools(&self) {
        let bin = self.path("bin");
        if self.config.database.enabled
            && let Some(home) = tools::phpmyadmin(&bin)
            && let Ok(secret) = tools::secret(&self.path("etc").join("phpmyadmin-secret"))
        {
            let tmp = self.path("tmp").join(tools::PHPMYADMIN);
            let _ = fs::create_dir_all(&tmp);
            let config = tools::phpmyadmin_config(self.config.database.port, &secret, &tmp);
            let _ = tools::write_marked(&home.join("config.inc.php"), &config);
        }
        if let Ok((php, ini)) = self.php_cli()
            && let Some(home) = php.parent()
        {
            let _ = tools::write_commands(&bin, home, &ini);
        }
    }

    /// The stack's PHP program (`php.exe`) and its `php.ini`, for running
    /// PHP tools such as Composer by hand.
    pub fn php_cli(&self) -> Result<(PathBuf, PathBuf), Problem> {
        if !self.config.php.enabled {
            return Err(Problem::new(format!(
                "PHP is turned off: set [php] enabled = true in {CONFIG_FILE}."
            )));
        }
        let install = self.php_install("")?;
        let ini = self.path("etc").join("php").join("php.ini");
        Ok((install.home.join("php.exe"), ini))
    }

    /// The local certificate authority, created on first use.
    /// The authority must vouch for the stack's domain: one made before
    /// that domain was picked, which cannot, is retired for a new one (whose
    /// certificate is not trusted yet: `haskone-dev trust`).
    pub fn authority(&self) -> Result<Authority, Problem> {
        Authority::load_for(&self.path("ssl"), &self.owner, self.domain()).map_err(Problem::new)
    }

    /// Whether HTTPS is on for a web server that runs.
    fn https(&self) -> bool {
        (self.config.apache.enabled && self.config.apache.https().is_some())
            || (self.config.nginx.enabled && self.config.nginx.https().is_some())
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    /// The sites' local domain besides `.localhost`.
    pub fn domain(&self) -> &str {
        &self.config.domain
    }

    pub fn www(&self) -> PathBuf {
        self.root.join(&self.config.www)
    }

    pub fn logs(&self) -> PathBuf {
        self.path("logs")
    }

    pub fn run_dir(&self) -> PathBuf {
        self.path("run")
    }

    /// The PHP pools: the `[php]` one first, then one per other PHP the
    /// sites ask for, each on the next `workers` ports.
    pub fn pools(&self) -> Vec<Pool> {
        let php = &self.config.php;
        if !php.enabled {
            return Vec::new();
        }
        let mut wanted: Vec<&str> = self
            .config
            .sites
            .values()
            .map(|site| site.php.trim())
            .filter(|w| !w.is_empty())
            .collect();
        wanted.sort_unstable();
        wanted.dedup();
        std::iter::once("")
            .chain(wanted)
            .enumerate()
            .map(|(index, wanted)| Pool {
                name: if index == 0 {
                    "php".into()
                } else {
                    format!("php{index}")
                },
                wanted: wanted.to_owned(),
                ports: (0..u32::from(php.workers))
                    .filter_map(|k| {
                        let offset = index as u32 * u32::from(php.workers) + k;
                        u16::try_from(u32::from(php.port) + offset).ok()
                    })
                    .collect(),
            })
            .collect()
    }

    /// The pool a site's requests go to.
    pub fn site_pool<'a>(&self, pools: &'a [Pool], site: &str) -> Option<&'a Pool> {
        let wanted = self
            .config
            .sites
            .get(site)
            .map(|s| s.php.trim())
            .unwrap_or("");
        pools
            .iter()
            .find(|pool| pool.wanted == wanted)
            .or(pools.first())
    }

    /// The web server's ports, HTTP then HTTPS: Apache's, else Nginx's;
    /// none when both are off.
    pub fn web_ports(&self) -> Option<(u16, Option<u16>)> {
        let (apache, nginx) = (&self.config.apache, &self.config.nginx);
        if apache.enabled {
            Some((apache.port, apache.https()))
        } else if nginx.enabled {
            Some((nginx.port, nginx.https()))
        } else {
            None
        }
    }

    /// The programs a start runs, by the names the supervisor gives them,
    /// with the port each listens on: what a stopped stack lists. Nothing
    /// is checked or written.
    pub fn programs(&self) -> Vec<(String, Option<u16>)> {
        let mut programs = Vec::new();
        let config = &self.config;
        for pool in self.pools() {
            let label = php_label(&pool);
            for (i, port) in pool.ports.iter().enumerate() {
                programs.push((format!("{label}-{}", i + 1), Some(*port)));
            }
        }
        if config.database.enabled {
            programs.push(("database".to_owned(), Some(config.database.port)));
        }
        if config.apache.enabled {
            programs.push(("apache".to_owned(), Some(config.apache.port)));
        }
        if config.nginx.enabled {
            programs.push(("nginx".to_owned(), Some(config.nginx.port)));
        }
        for worker in &config.workers {
            if worker.enabled {
                programs.push((format!("worker-{}", worker.name), None));
            }
        }
        for app in self.apps() {
            if app.command.is_some() {
                programs.push((app.program_name(), Some(app.port)));
            }
        }
        if let Some(port) = self.freellmapi_port() {
            programs.push((crate::freellmapi::PROGRAM.to_owned(), Some(port)));
        }
        if let Some(port) = self.llamacpp_port() {
            programs.push((crate::llamacpp::PROGRAM.to_owned(), Some(port)));
        }
        programs
    }

    /// llama.cpp's port while it is installed and on: then the stack runs it.
    pub fn llamacpp_port(&self) -> Option<u16> {
        let settings = &self.config.llamacpp;
        (settings.enabled && crate::llamacpp::home(&self.path("bin")).is_some())
            .then_some(settings.port())
    }

    /// The folder of GGUF files the user already has, which llama.cpp serves
    /// besides the models it downloads: `[llamacpp] models_dir`, else the
    /// models of the folder an earlier `[ai_studio]` named, which stay usable
    /// although the stack no longer runs that program. None when there is none.
    pub fn own_models(&self) -> Option<PathBuf> {
        let named = self.config.llamacpp.models_dir.trim();
        let folder = if named.is_empty() {
            let studio = self.config.ai_studio.home.trim();
            if studio.is_empty() {
                return None;
            }
            self.root.join(studio).join("app").join("llm-models")
        } else {
            self.root.join(named)
        };
        folder.is_dir().then_some(folder)
    }

    /// FreeLLMAPI's port while it is installed and on: then the stack runs it.
    pub fn freellmapi_port(&self) -> Option<u16> {
        let settings = &self.config.freellmapi;
        (settings.enabled && crate::freellmapi::home(&self.path("bin")).is_some())
            .then_some(settings.port)
    }

    /// The sites served as apps (`[sites.<name>] port`), by name.
    pub fn apps(&self) -> Vec<apps::App> {
        self.config
            .sites
            .iter()
            .filter(|(_, s)| s.port != 0)
            .map(|(name, s)| apps::App {
                site: name.clone(),
                port: s.port,
                command: (!s.command.trim().is_empty()).then(|| s.command.clone()),
            })
            .collect()
    }

    /// What keeps the apps that run with the stack from starting: no
    /// Node.js, or a port that is the stack's own or already in use.
    fn app_problems(&self, platform: &dyn Platform, sites: &[Site]) -> Vec<Problem> {
        let mut problems = Vec::new();
        let running: Vec<apps::App> = self
            .apps()
            .into_iter()
            .filter(|app| app.command.is_some() && sites.iter().any(|s| s.name == app.site))
            .collect();
        if !running.is_empty()
            && apps::node_home(&self.path("bin")).is_none()
            && !apps::node_on_path()
        {
            problems.push(node_missing());
        }
        let stack_ports: Vec<u16> = self.ports().iter().map(|(port, _)| *port).collect();
        for (index, app) in running.iter().enumerate() {
            let other = stack_ports.contains(&app.port)
                || running[..index].iter().any(|a| a.port == app.port);
            let holder = platform
                .port_holders(haskone_platform::Protocol::Tcp, app.port)
                .ok()
                .and_then(|holders| holders.into_iter().next());
            let busy = match &holder {
                Some(h) if !h.name.is_empty() => Some(format!("{} (PID {})", h.name, h.pid)),
                Some(h) => Some(format!("PID {}", h.pid)),
                None => None,
            };
            let reason = if other {
                Some("another server of the stack".to_owned())
            } else {
                busy
            };
            if let Some(reason) = reason {
                problems.push(Problem::new(format!(
                    "Port {} of the app {} is used by {reason}: give it another with `{CLI} app {} on --port <port>`.",
                    app.port, app.site, app.site
                )));
            }
        }
        problems
    }

    /// Every port the stack listens on, with the setting that chooses it.
    pub fn ports(&self) -> Vec<(u16, &'static str)> {
        let mut ports = Vec::new();
        let apache = &self.config.apache;
        if apache.enabled {
            ports.push((apache.port, "[apache] port"));
            if let Some(port) = apache.https() {
                ports.push((port, "[apache] https_port"));
            }
        }
        let nginx = &self.config.nginx;
        if nginx.enabled {
            ports.push((nginx.port, "[nginx] port"));
            if let Some(port) = nginx.https() {
                ports.push((port, "[nginx] https_port"));
            }
        }
        for pool in self.pools() {
            for port in pool.ports {
                ports.push((port, "[php] port"));
            }
        }
        if self.config.database.enabled {
            ports.push((self.config.database.port, "[database] port"));
        }
        ports.extend(self.ai_ports());
        ports
    }

    /// The AI servers' ports, with the setting that chooses each.
    fn ai_ports(&self) -> Vec<(u16, &'static str)> {
        let router = self.freellmapi_port().map(|port| (port, "[ai] port"));
        let local = self.llamacpp_port().map(|port| (port, "[llamacpp] port"));
        router.into_iter().chain(local).collect()
    }

    /// What keeps a part's ports from being used: one set for two servers,
    /// or held by another program. The other part's are not looked at, as
    /// it may be running.
    fn port_problems(&self, platform: &dyn Platform, part: Part) -> Vec<Problem> {
        let ports = self.ports();
        let ai = ports.len() - self.ai_ports().len();
        let own = match part {
            Part::Web => 0..ai,
            Part::Ai => ai..ports.len(),
        };
        let taken: Vec<u16> = ports.iter().map(|(port, _)| *port).collect();
        own.filter_map(|at| {
            let (port, setting) = ports[at];
            if taken[..at].contains(&port) {
                return Some(Problem::new(format!(
                    "Port {port} is set for two servers: change {setting} in {CONFIG_FILE}."
                )));
            }
            port_problem(platform, port, setting, &taken)
        })
        .collect()
    }

    /// The servers turned on that have no install and that the catalog can
    /// install, as `install` names them (`apache`, `php`, `mariadb`…) with the
    /// name to show: what a new stack needs before its first start. A server
    /// whose configured folder is wrong is not here; `prepare` reports it.
    pub fn missing_installs(&self) -> Vec<(String, String)> {
        let mut problems = Vec::new();
        if self.config.apache.enabled {
            problems.extend(
                self.install("apache", &self.config.apache.home, &["bin/httpd"])
                    .err(),
            );
        }
        if self.config.nginx.enabled {
            problems.extend(
                self.install("nginx", &self.config.nginx.home, &["nginx"])
                    .err(),
            );
        }
        if self.config.php.enabled {
            problems.extend(self.php_install("").err());
        }
        if self.config.database.enabled {
            problems.extend(
                self.install(
                    "database",
                    &self.config.database.home,
                    &["bin/mariadbd", "bin/mysqld"],
                )
                .err(),
            );
        }
        let mut missing: Vec<(String, String)> = Vec::new();
        for problem in problems {
            for action in problem.finding.map(|f| f.actions).unwrap_or_default() {
                if let Action::Install { service, name } = action
                    && !missing.iter().any(|(id, _)| *id == service)
                {
                    missing.push((service, name));
                }
            }
        }
        missing
    }

    /// Checks the part's installs and ports, writes its configuration and
    /// returns the programs to supervise in start order. Reports every
    /// problem found, not just the first.
    pub fn prepare(
        &self,
        platform: &dyn Platform,
        part: Part,
    ) -> Result<Vec<Program>, Vec<Problem>> {
        match part {
            Part::Web => self.prepare_web(platform),
            Part::Ai => self.prepare_ai(platform),
        }
    }

    /// The web server, PHP, the database (its data folder is made when it is
    /// new), workers and apps.
    fn prepare_web(&self, platform: &dyn Platform) -> Result<Vec<Program>, Vec<Problem>> {
        let mut problems = Vec::new();
        let apache = self
            .config
            .apache
            .enabled
            .then(|| self.install("apache", &self.config.apache.home, &["bin/httpd"]));
        let nginx = self
            .config
            .nginx
            .enabled
            .then(|| self.install("nginx", &self.config.nginx.home, &["nginx"]));
        let pools = self.pools();
        let php_installs: Vec<Result<Install, Problem>> = pools
            .iter()
            .map(|pool| self.php_install(&pool.wanted))
            .collect();
        let database = self.config.database.enabled.then(|| {
            self.install(
                "database",
                &self.config.database.home,
                &["bin/mariadbd", "bin/mysqld"],
            )
        });
        let found = |slot: Option<Result<Install, Problem>>, problems: &mut Vec<Problem>| match slot
        {
            Some(Ok(install)) => Some(install),
            Some(Err(problem)) => {
                problems.push(problem);
                None
            }
            None => None,
        };
        let apache = found(apache, &mut problems);
        let nginx = found(nginx, &mut problems);
        let mut php = Vec::new();
        for install in php_installs {
            match install {
                Ok(install) => php.push(install),
                Err(problem) => problems.push(problem),
            }
        }
        let database = found(database, &mut problems);
        let (sites, _) = self.sites();
        for worker in &self.config.workers {
            if !worker.site.is_empty() && !sites.iter().any(|s| s.name == worker.site) {
                problems.push(Problem::new(format!(
                    "Worker {} belongs to site {}, which is not in {}.",
                    worker.name,
                    worker.site,
                    self.www().display()
                )));
            }
        }
        problems.extend(self.port_problems(platform, Part::Web));
        problems.extend(self.app_problems(platform, &sites));
        if !problems.is_empty() {
            return Err(problems);
        }

        let logs = self.logs();
        let run = self.run_dir();
        let tmp = self.path("tmp");
        let www = self.www();
        for dir in [&logs, &run, &tmp] {
            if let Err(e) = fs::create_dir_all(dir) {
                return Err(vec![Problem::new(format!(
                    "cannot create {}: {e}",
                    dir.display()
                ))]);
            }
        }
        let _ = fs::create_dir_all(&www);
        // The landing page took over from the start page earlier versions
        // put in an empty www/; an untouched copy would hide it.
        let start_page = www.join("index.php");
        if fs::read_to_string(&start_page).is_ok_and(|text| text == START_PAGE) {
            let _ = fs::remove_file(&start_page);
        }

        // Sites and their certificates.
        let domain = self.domain();
        let site_names: Vec<Vec<String>> = sites.iter().map(|s| s.server_names(domain)).collect();
        let localhost = vec!["localhost".to_owned()];
        let mut default_cert = None;
        let mut site_certs = vec![None; sites.len()];
        if self.https() {
            let authority = self.authority().map_err(|p| vec![p])?;
            let dir = self.path("ssl").join("sites");
            default_cert = Some(
                authority
                    .ensure_site(&dir, "localhost", &localhost)
                    .map_err(|e| vec![Problem::new(e)])?,
            );
            for (index, site) in sites.iter().enumerate() {
                let cert = authority
                    .ensure_site(&dir, &site.name, &site_names[index])
                    .map_err(|e| {
                        vec![Problem::new(format!(
                            "the certificate for {}: {e}",
                            site.name
                        ))]
                    })?;
                site_certs[index] = Some(cert);
            }
        }
        fn tls(cert: &Option<SiteCert>) -> Option<(&Path, &Path)> {
            cert.as_ref().map(|c| (c.cert.as_path(), c.key.as_path()))
        }
        let landing = self.write_landing(&sites, &apache, &nginx, &php, &database);
        let default_host = templates::Host {
            names: &localhost,
            root: &www,
            tls: tls(&default_cert),
            php: None,
            landing: landing.as_deref(),
            proxy: None,
        };
        let site_hosts: Vec<templates::Host> = sites
            .iter()
            .enumerate()
            .map(|(index, site)| templates::Host {
                names: &site_names[index],
                root: &site.root,
                tls: tls(&site_certs[index]),
                php: self
                    .site_pool(&pools, &site.name)
                    .filter(|pool| !pool.wanted.is_empty())
                    .map(|pool| pool.name.as_str()),
                landing: None,
                proxy: self
                    .config
                    .sites
                    .get(&site.name)
                    .map(|s| s.port)
                    .filter(|p| *p != 0),
            })
            .collect();

        let mut programs = Vec::new();
        let mut database_port = None;
        if let Some(install) = database {
            match self.prepare_database(platform, &install, &logs, &run) {
                Ok(program) => {
                    database_port = Some(self.config.database.port);
                    programs.push(program);
                }
                Err(problem) => return Err(vec![problem]),
            }
        }
        for (pool, install) in pools.iter().zip(&php) {
            match self.prepare_php(pool, install, &logs, &tmp) {
                Ok(workers) => programs.extend(workers),
                Err(problem) => return Err(vec![problem]),
            }
        }
        self.write_tools();
        if let Some(install) = apache {
            let etc = self.path("etc/apache");
            let config = etc.join("httpd.conf");
            let text = templates::apache(&templates::Apache {
                home: &install.home,
                www: &www,
                logs: &logs,
                run: &run,
                port: self.config.apache.port,
                https_port: self.config.apache.https(),
                php: &pools,
                database_port,
                default: default_host,
                sites: &site_hosts,
            });
            if let Err(problem) = write(&config, &text) {
                return Err(vec![problem]);
            }
            let config_arg = templates::slash(&config);
            // A configuration Apache rejects never replaces a working one
            // at run time; at start it stops here with Apache's own words.
            let check = Command::new(&install.exe)
                .args(["-t", "-f", &config_arg])
                .stdin(Stdio::null())
                .output();
            match check {
                Ok(output) if output.status.success() => {}
                Ok(output) => {
                    let said = String::from_utf8_lossy(&output.stderr);
                    return Err(vec![Problem::new(format!(
                        "Apache rejects the generated configuration {}:\n{}",
                        config.display(),
                        said.trim()
                    ))]);
                }
                Err(e) => {
                    return Err(vec![Problem::new(format!(
                        "cannot run {}: {e}",
                        install.exe.display()
                    ))]);
                }
            }
            programs.push(Program {
                name: "apache".into(),
                exe: install.exe.clone(),
                args: vec!["-f".into(), config_arg],
                env: Vec::new(),
                cwd: Some(install.home.clone()),
                log: logs.join("apache.log"),
                ready_port: Some(self.config.apache.port),
                stop: None,
                shell: None,
            });
        }
        if let Some(install) = nginx {
            let program = self.prepare_nginx(
                &install,
                &logs,
                &run,
                &tmp,
                &pools,
                database_port,
                default_host,
                &site_hosts,
            );
            programs.push(program.map_err(|p| vec![p])?);
        }
        // Workers come last in the list. They start with the servers, not
        // after them: one that needs the database should retry, as queue
        // workers do.
        programs.extend(
            self.prepare_workers(&sites, &pools, &php, database_port, &logs)
                .map_err(|p| vec![p])?,
        );
        let node = apps::node_home(&self.path("bin"));
        for app in self.apps() {
            if let (Some(command), Some(site)) =
                (&app.command, sites.iter().find(|s| s.name == app.site))
            {
                programs.push(apps::program(
                    &app,
                    command,
                    &site.folder,
                    node.as_deref(),
                    database_port,
                    &logs,
                ));
            }
        }
        Ok(programs)
    }

    /// The AI servers: the router, then llama.cpp.
    fn prepare_ai(&self, platform: &dyn Platform) -> Result<Vec<Program>, Vec<Problem>> {
        let problems = self.port_problems(platform, Part::Ai);
        if !problems.is_empty() {
            return Err(problems);
        }
        let logs = self.logs();
        for dir in [&logs, &Part::Ai.run_dir(&self.root)] {
            fs::create_dir_all(dir).map_err(|e| {
                vec![Problem::new(format!(
                    "cannot create {}: {e}",
                    dir.display()
                ))]
            })?;
        }
        let mut programs = Vec::new();
        if let (Some(port), Some(home)) = (
            self.freellmapi_port(),
            crate::freellmapi::home(&self.path("bin")),
        ) {
            let etc = self.path("etc").join(crate::freellmapi::ID);
            let launcher = etc.join("run.mjs");
            let data = self.path("data").join(crate::freellmapi::ID);
            // Its dashboard in the product's colours and name; the install's
            // own when the copy cannot be made, so the server still starts.
            let branded = etc.join("client");
            let client = match crate::freellmapi::brand_dashboard(&home, &branded) {
                Ok(()) => branded,
                Err(_) => crate::freellmapi::dashboard(&home),
            };
            for (file, text) in crate::freellmapi::launcher_files(&etc) {
                write(&file, text).map_err(|p| vec![p])?;
            }
            write(
                &launcher,
                &crate::freellmapi::launcher(&home, &data, &client, port),
            )
            .map_err(|p| vec![p])?;
            programs.push(crate::freellmapi::program(&home, &launcher, port, &logs));
        }
        if let (Some(port), Some(home)) = (
            self.llamacpp_port(),
            crate::llamacpp::home(&self.path("bin")),
        ) {
            let models = self.path("data").join(crate::llamacpp::MODELS);
            std::fs::create_dir_all(&models).map_err(|e| {
                vec![Problem::new(format!(
                    "cannot create {}: {}",
                    models.display(),
                    e.kind()
                ))]
            })?;
            programs.push(crate::llamacpp::program(
                &home,
                &models,
                self.own_models().as_deref(),
                &self.config.llamacpp,
                port,
                &logs,
            ));
        }
        Ok(programs)
    }

    fn prepare_workers(
        &self,
        sites: &[Site],
        pools: &[Pool],
        php: &[Install],
        database_port: Option<u16>,
        logs: &Path,
    ) -> Result<Vec<Program>, Problem> {
        let mut programs = Vec::new();
        for worker in self.config.workers.iter().filter(|w| w.enabled) {
            let site = sites.iter().find(|s| s.name == worker.site);
            let cwd = if !worker.cwd.as_os_str().is_empty() {
                self.root.join(&worker.cwd)
            } else if let Some(site) = site {
                site.folder.clone()
            } else {
                self.root.clone()
            };
            let mut env = Vec::new();
            if !worker.env_file.as_os_str().is_empty() {
                env.extend(
                    workers::read_env_file(&self.root.join(&worker.env_file))
                        .map_err(|e| Problem::new(format!("Worker {}: {e}", worker.name)))?,
                );
            }
            env.extend(worker.env.iter().map(|(k, v)| (k.clone(), v.clone())));
            // The site's PHP (or the [php] one) first on PATH, so that
            // `php artisan ...` runs the version the site is served with.
            let pool = site
                .and_then(|site| self.site_pool(pools, &site.name))
                .or(pools.first());
            if let Some(install) = pool
                .and_then(|pool| pools.iter().position(|p| p == pool))
                .and_then(|index| php.get(index))
            {
                let mut path = vec![install.home.clone()];
                path.extend(
                    std::env::var_os("PATH")
                        .map_or_else(Vec::new, |p| std::env::split_paths(&p).collect()),
                );
                if let Ok(joined) = std::env::join_paths(path)
                    && !env.iter().any(|(k, _)| k.eq_ignore_ascii_case("PATH"))
                {
                    env.push(("PATH".into(), joined.to_string_lossy().into_owned()));
                }
            }
            if let Some(port) = database_port {
                for name in templates::DATABASE_PORT_NAMES {
                    env.push((name.into(), port.to_string()));
                }
            }
            programs.push(Program {
                name: format!("worker-{}", worker.name),
                exe: PathBuf::from(&worker.command),
                args: Vec::new(),
                env,
                cwd: Some(cwd),
                log: logs.join(format!("worker-{}.log", worker.name)),
                ready_port: None,
                stop: None,
                shell: Some(worker.command.clone()),
            });
        }
        Ok(programs)
    }

    /// The PHP install a pool asks for: `[php] home` (or the newest in
    /// `bin/php/`) for the first pool; a folder, or the newest installed
    /// version matching `wanted`, for the others. Versions are looked for
    /// in `bin/php/` and beside `[php] home` (a Laragon `bin/php` folder).
    /// haskone Studio's program (`[studio] exe`, else `gui::usual_places`),
    /// or why it cannot be used.
    pub fn studio_exe(&self) -> Result<PathBuf, String> {
        let configured = &self.config.gui.exe;
        let configured = (!configured.as_os_str().is_empty()).then(|| self.root.join(configured));
        let usual = crate::gui::usual_places(
            std::env::current_exe().ok().as_deref(),
            crate::editors::Places::here().local_app_data.as_deref(),
            cfg!(debug_assertions),
        );
        crate::gui::find(configured.as_deref(), usual, Path::is_file)
    }

    /// The editors a site can be opened in on this machine
    /// (`editors::installed`), haskone Studio first when it is installed.
    pub fn editors(&self) -> Vec<crate::editors::Editor> {
        crate::editors::installed(
            &self.root,
            &self.config.editors,
            self.studio_exe().ok(),
            &crate::editors::Places::here(),
        )
    }

    /// The PHP install a site has asked for in `[sites.<name>]`, as a start
    /// would find it: none when it uses the `[php]` one, or when the one it
    /// asks for is not installed.
    pub fn site_php_home(&self, site: &str) -> Option<PathBuf> {
        let wanted = self.config.sites.get(site)?.php.trim();
        if wanted.is_empty() {
            return None;
        }
        self.php_install(wanted).ok().map(|install| install.home)
    }

    fn php_install(&self, wanted: &str) -> Result<Install, Problem> {
        if wanted.is_empty() {
            return self.install("php", &self.config.php.home, &["php-cgi"]);
        }
        if wanted.contains(['/', '\\', ':']) {
            return self.install("php", Path::new(wanted), &["php-cgi"]);
        }
        let mut places = vec![self.path("bin").join("php")];
        if !self.config.php.home.as_os_str().is_empty()
            && let Some(parent) = self.root.join(&self.config.php.home).parent()
        {
            places.push(parent.to_path_buf());
        }
        let mut found: Vec<PathBuf> = places
            .iter()
            .flat_map(|place| subfolders(place))
            .filter(|home| {
                home.file_name()
                    .and_then(|n| folder_version(&n.to_string_lossy()))
                    .is_some_and(|v| crate::catalog::version_matches(&v, wanted))
            })
            .filter(|home| exists_exe(&home.join("php-cgi")))
            .collect();
        found.sort_by(|a, b| compare_versions(&b.to_string_lossy(), &a.to_string_lossy()));
        let home = found.into_iter().next().ok_or_else(|| {
            Problem::new(format!(
                "PHP {wanted}, which a site in [sites] asks for, is not installed: run \
                 `{CLI} install php {wanted}`, or change the site's php in {CONFIG_FILE}."
            ))
        })?;
        let exe = home
            .join("php-cgi")
            .with_extension(std::env::consts::EXE_EXTENSION);
        Ok(Install { home, exe })
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_nginx(
        &self,
        install: &Install,
        logs: &Path,
        run: &Path,
        tmp: &Path,
        pools: &[Pool],
        database_port: Option<u16>,
        default: templates::Host,
        sites: &[templates::Host],
    ) -> Result<Program, Problem> {
        // Nginx opens `<prefix>/logs/error.log` before it reads its
        // configuration, so the prefix is a folder of the stack's own.
        let prefix = self.path("etc/nginx");
        let temporary = tmp.join("nginx");
        for dir in [prefix.join("logs"), prefix.join("temp"), temporary.clone()] {
            fs::create_dir_all(&dir)
                .map_err(|e| Problem::new(format!("cannot create {}: {e}", dir.display())))?;
        }
        let config = prefix.join("nginx.conf");
        let www = self.www();
        write(
            &config,
            &templates::nginx(&templates::Nginx {
                home: &install.home,
                www: &www,
                logs,
                run,
                tmp: &temporary,
                port: self.config.nginx.port,
                https_port: self.config.nginx.https(),
                php: pools,
                database_port,
                default,
                sites,
            }),
        )?;
        let base = vec![
            "-p".to_owned(),
            format!("{}/", templates::slash(&prefix)),
            "-c".to_owned(),
            templates::slash(&config),
        ];
        let check = Command::new(&install.exe)
            .args(&base)
            .arg("-t")
            .current_dir(&install.home)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| Problem::new(format!("cannot run {}: {e}", install.exe.display())))?;
        if !check.status.success() {
            return Err(Problem::new(format!(
                "Nginx rejects the generated configuration {}:\n{}",
                config.display(),
                String::from_utf8_lossy(&check.stderr).trim()
            )));
        }
        let mut stop = base.clone();
        stop.extend(["-s".to_owned(), "quit".to_owned()]);
        Ok(Program {
            name: "nginx".into(),
            exe: install.exe.clone(),
            args: base,
            env: Vec::new(),
            cwd: Some(install.home.clone()),
            log: logs.join("nginx.log"),
            ready_port: Some(self.config.nginx.port),
            stop: Some(StopCommand {
                exe: install.exe.clone(),
                args: stop,
            }),
            shell: None,
        })
    }

    fn prepare_php(
        &self,
        pool: &Pool,
        install: &Install,
        logs: &Path,
        tmp: &Path,
    ) -> Result<Vec<Program>, Problem> {
        let available = extensions(&install.home.join("ext"));
        let config = if pool.wanted.is_empty() {
            self.path("etc/php/php.ini")
        } else {
            self.path("etc/php").join(&pool.name).join("php.ini")
        };
        let label = php_label(pool);
        let ports = &pool.ports;
        write(
            &config,
            &templates::php(&templates::Php {
                home: &install.home,
                logs,
                tmp,
                available: &available,
                config: &config,
            }),
        )?;
        let config_arg = templates::slash(&config);
        Ok(ports
            .iter()
            .enumerate()
            .map(|(i, port)| Program {
                name: format!("{label}-{}", i + 1),
                exe: install.exe.clone(),
                args: vec![
                    "-b".into(),
                    format!("127.0.0.1:{port}"),
                    "-c".into(),
                    config_arg.clone(),
                ],
                // 0: serve requests until stopped, instead of ending after 500.
                env: vec![("PHP_FCGI_MAX_REQUESTS".into(), "0".into())],
                cwd: Some(install.home.clone()),
                log: logs.join(format!("{label}-{}.log", i + 1)),
                ready_port: Some(*port),
                stop: None,
                shell: None,
            })
            .collect())
    }

    /// The installed database server's kind (`mariadb` or `mysql`): none
    /// while the database is off or not installed.
    pub fn database_kind(&self) -> Option<&'static str> {
        let config = &self.config.database;
        if !config.enabled {
            return None;
        }
        let install = self
            .install("database", &config.home, &["bin/mariadbd", "bin/mysqld"])
            .ok()?;
        Some(self.database_data(&install).0.id())
    }

    /// Where the installed database server keeps its databases.
    pub fn database_folder(&self) -> Option<PathBuf> {
        let config = &self.config.database;
        let install = self
            .install("database", &config.home, &["bin/mariadbd", "bin/mysqld"])
            .ok()?;
        config.enabled.then(|| self.database_data(&install).1)
    }

    /// The access log of the web server that serves the projects.
    pub fn access_log(&self) -> PathBuf {
        self.logs().join(if self.config.apache.enabled {
            "apache-access.log"
        } else {
            "nginx-access.log"
        })
    }

    /// The database server's kind and data folder.
    fn database_data(&self, install: &Install) -> (Flavor, PathBuf) {
        let bin = install.home.join("bin");
        let flavor = if exists_exe(&bin.join("mariadbd"))
            || exists_exe(&bin.join("mariadb-install-db"))
            || exists_exe(&bin.join("mysql_install_db"))
        {
            Flavor::MariaDb
        } else {
            Flavor::MySql
        };
        let data = if self.config.database.data.as_os_str().is_empty() {
            self.path("data").join(flavor.id())
        } else {
            self.root.join(&self.config.database.data)
        };
        (flavor, data)
    }

    /// The checks `prepare` makes before it starts anything, without
    /// writing a file: missing servers, busy ports and a data folder another
    /// program holds. Call it while the part is stopped: its own servers
    /// hold its ports while it runs.
    pub fn diagnose(&self, platform: &dyn Platform, part: Part) -> Vec<Problem> {
        if part == Part::Ai {
            return self.port_problems(platform, part);
        }
        let mut problems = Vec::new();
        let config = &self.config;
        if config.apache.enabled
            && let Err(problem) = self.install("apache", &config.apache.home, &["bin/httpd"])
        {
            problems.push(problem);
        }
        if config.nginx.enabled
            && let Err(problem) = self.install("nginx", &config.nginx.home, &["nginx"])
        {
            problems.push(problem);
        }
        for pool in self.pools() {
            if let Err(problem) = self.php_install(&pool.wanted) {
                problems.push(problem);
            }
        }
        problems.extend(self.port_problems(platform, part));
        problems.extend(self.app_problems(platform, &self.sites().0));
        if config.database.enabled {
            match self.install(
                "database",
                &config.database.home,
                &["bin/mariadbd", "bin/mysqld"],
            ) {
                Ok(install) => {
                    let (_, data) = self.database_data(&install);
                    if let Some(finding) = diagnosis::data_locks(platform, &data) {
                        problems.push(Problem::found(finding));
                    }
                }
                Err(problem) => problems.push(problem),
            }
        }
        problems
    }

    /// A server's own error logs, after the output log the supervisor keeps
    /// (`logs/<name>.log`): where it writes why it stopped.
    pub fn error_logs(&self, name: &str) -> Vec<PathBuf> {
        let logs = self.logs();
        let mut found = vec![logs.join(format!("{name}.log"))];
        let own = match name {
            "apache" => Some("apache-error.log"),
            "nginx" => Some("nginx-error.log"),
            _ if name.starts_with("php") => Some("php-error.log"),
            _ => None,
        };
        found.extend(own.map(|file| logs.join(file)));
        found
    }

    fn prepare_database(
        &self,
        platform: &dyn Platform,
        install: &Install,
        logs: &Path,
        run: &Path,
    ) -> Result<Program, Problem> {
        let bin = install.home.join("bin");
        let (flavor, data) = self.database_data(install);
        if let Some(finding) = diagnosis::data_locks(platform, &data) {
            return Err(Problem::found(finding));
        }
        let config = self.path("etc/database/my.ini");
        write(
            &config,
            &templates::database(&templates::Database {
                flavor,
                home: &install.home,
                data: &data,
                run,
                port: self.config.database.port,
            }),
        )?;
        let defaults = format!("--defaults-file={}", templates::slash(&config));
        if !data.join("mysql").is_dir() {
            initialize(
                flavor,
                install,
                &bin,
                &data,
                &defaults,
                self.config.database.port,
                logs,
            )?;
        }
        let admin = ["mariadb-admin", "mysqladmin"]
            .iter()
            .map(|name| {
                bin.join(name)
                    .with_extension(std::env::consts::EXE_EXTENSION)
            })
            .find(|path| path.is_file());
        Ok(Program {
            name: "database".into(),
            exe: install.exe.clone(),
            args: vec![defaults.clone(), "--console".into()],
            env: Vec::new(),
            cwd: Some(install.home.clone()),
            log: logs.join("database.log"),
            ready_port: Some(self.config.database.port),
            // A database must be shut down, not ended: InnoDB would recover
            // on the next start, but a clean stop is faster and safer.
            stop: admin.map(|exe| StopCommand {
                exe,
                args: vec![defaults, "shutdown".into()],
            }),
            shell: None,
        })
    }

    /// Finds a server install: the configured folder, or the newest one in `bin/<service>/`.
    fn install(&self, service: &str, home: &Path, candidates: &[&str]) -> Result<Install, Problem> {
        let configured = !home.as_os_str().is_empty();
        let homes: Vec<PathBuf> = if configured {
            // Rebuilt from its parts: `bin/php/x` written in the settings
            // file gets the system's separators, so paths read as one.
            let home: PathBuf = self.root.join(home).components().collect();
            // Archives often hold one top folder (`Apache24/`): accept either.
            let mut homes = vec![home.clone()];
            homes.extend(subfolders(&home));
            homes
        } else {
            let mut versions = subfolders(&self.path("bin").join(service));
            versions.sort_by(|a, b| compare_versions(&b.to_string_lossy(), &a.to_string_lossy()));
            versions
        };
        for home in homes {
            for candidate in candidates {
                let exe = home
                    .join(candidate)
                    .with_extension(std::env::consts::EXE_EXTENSION);
                if exe.is_file() {
                    return Ok(Install { home, exe });
                }
            }
        }
        if !configured {
            return Err(not_installed(service));
        }
        let section = service;
        Err(Problem::new(format!(
            "{} is not found in {}: set [{section}] home in {CONFIG_FILE} to the folder that holds {}.",
            display_name(service),
            self.root.join(home).display(),
            candidates[0]
        )))
    }
}

struct Install {
    home: PathBuf,
    exe: PathBuf,
}

/// A server with no install: the catalog's newest is one click away, and
/// the other ways are told after it.
fn not_installed(service: &str) -> Problem {
    let summary = format!("{} is not installed.", display_name(service));
    let other = format!(
        "Or unpack a build into bin\\{service}\\<version> in the stack folder, set [{service}] home in {CONFIG_FILE}, or turn it off with [{service}] enabled = false."
    );
    let message = format!("{summary} {other}");
    // The database the catalog installs is MariaDB.
    let (id, name) = match service {
        "database" => ("mariadb", "MariaDB"),
        other => (other, display_name(other)),
    };
    Problem {
        message,
        finding: Some(Finding {
            summary,
            details: vec![other],
            actions: vec![Action::Install {
                service: id.to_owned(),
                name: name.to_owned(),
            }],
        }),
    }
}

/// Apps run with the stack and no Node.js to run them.
fn node_missing() -> Problem {
    let summary =
        "Node.js is not installed, and the apps that run with the stack need it.".to_owned();
    let other = concat!(
        "Or install it from nodejs.org so that node is on PATH, or stop running the apps with `",
        haskone_brand::cli!(),
        " app <site> off`."
    )
    .to_owned();
    Problem {
        message: format!("{summary} {other}"),
        finding: Some(Finding {
            summary,
            details: vec![other],
            actions: vec![Action::Install {
                service: "node".to_owned(),
                name: "Node.js".to_owned(),
            }],
        }),
    }
}

fn display_name(service: &str) -> &str {
    match service {
        "apache" => "Apache",
        "nginx" => "Nginx",
        "php" => "PHP",
        "database" => "MariaDB or MySQL",
        other => other,
    }
}

/// Explains who holds a port the stack needs. `taken` are the stack's
/// other ports, which an offered replacement must not be.
fn port_problem(
    platform: &dyn Platform,
    port: u16,
    setting: &str,
    taken: &[u16],
) -> Option<Problem> {
    let free = |candidate: u16| {
        !taken.contains(&candidate)
            && platform
                .port_holders(haskone_platform::Protocol::Tcp, candidate)
                .map_or_else(
                    |_| TcpListener::bind((Ipv4Addr::LOCALHOST, candidate)).is_ok(),
                    |holders| holders.is_empty(),
                )
    };
    diagnosis::port(platform, port, setting, &free).map(Problem::found)
}

fn initialize(
    flavor: Flavor,
    install: &Install,
    bin: &Path,
    data: &Path,
    defaults: &str,
    port: u16,
    logs: &Path,
) -> Result<(), Problem> {
    let mut command = match flavor {
        Flavor::MariaDb => {
            let tool = ["mariadb-install-db", "mysql_install_db"]
                .iter()
                .map(|name| {
                    bin.join(name)
                        .with_extension(std::env::consts::EXE_EXTENSION)
                })
                .find(|path| path.is_file())
                .ok_or_else(|| {
                    Problem::new(format!("{} has no mariadb-install-db tool", bin.display()))
                })?;
            let mut command = Command::new(tool);
            command
                .arg(format!("--datadir={}", templates::slash(data)))
                .arg(format!("--port={port}"));
            command
        }
        Flavor::MySql => {
            let mut command = Command::new(&install.exe);
            command.args([defaults, "--initialize-insecure", "--console"]);
            command
        }
    };
    if let Some(parent) = data.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let output = command
        .current_dir(&install.home)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| Problem::new(format!("cannot create the database's data folder: {e}")))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    let log = logs.join("database-init.log");
    let _ = fs::write(&log, &text);
    if output.status.success() && data.join("mysql").is_dir() {
        return Ok(());
    }
    // Leave no half-made folder behind: the next start tries again.
    let _ = fs::remove_dir_all(data);
    let tail: Vec<&str> = text.lines().rev().take(8).collect();
    let tail: Vec<&str> = tail.into_iter().rev().collect();
    Err(Problem::new(format!(
        "Creating the database's data folder failed (full output in {}):\n{}",
        log.display(),
        tail.join("\n")
    )))
}

fn write(path: &Path, text: &str) -> Result<(), Problem> {
    let fail = |e: std::io::Error| Problem::new(format!("cannot write {}: {e}", path.display()));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(fail)?;
    }
    fs::write(path, text).map_err(fail)
}

fn exists_exe(path: &Path) -> bool {
    path.with_extension(std::env::consts::EXE_EXTENSION)
        .is_file()
}

fn subfolders(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| e.path())
                .collect()
        })
        .unwrap_or_default()
}

/// Extension names a PHP `ext/` folder offers (`php_curl.dll` gives `curl`).
fn extensions(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().to_lowercase();
                    let stem = name
                        .strip_suffix(".dll")
                        .or_else(|| name.strip_suffix(".so"))?;
                    Some(stem.strip_prefix("php_").unwrap_or(stem).to_owned())
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Sets `key = value` in a section of `<root>/haskone.toml` (`["php"]`,
/// `["sites", "shop"]`), keeping the file's comments and layout. The file
/// is written only when the result is a valid configuration.
pub fn set_setting(root: &Path, section: &[&str], key: &str, value: &str) -> Result<(), Problem> {
    set_item(root, section, key, toml_edit::value(value))
}

/// Like [`set_setting`], for a number such as a port.
pub fn set_number(root: &Path, section: &[&str], key: &str, value: i64) -> Result<(), Problem> {
    set_item(root, section, key, toml_edit::value(value))
}

/// Removes `key` from a section of `haskone.toml`, keeping the rest as
/// written, and the section too once it is left empty (a `[sites.shop]`
/// with nothing in it). Nothing to remove is not an error.
pub fn clear_setting(root: &Path, section: &[&str], key: &str) -> Result<(), Problem> {
    let path = root.join(CONFIG_FILE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(Problem::new(format!("cannot read {}: {e}", path.display()))),
    };
    let mut document: toml_edit::DocumentMut = text
        .parse()
        .map_err(|e| Problem::new(format!("{} is not valid: {e}", path.display())))?;
    let Some((last, parents)) = section.split_last() else {
        return Err(Problem::new("a setting needs its section"));
    };
    let mut table = document.as_table_mut();
    for name in parents {
        match table.get_mut(name).and_then(toml_edit::Item::as_table_mut) {
            Some(inner) => table = inner,
            None => return Ok(()),
        }
    }
    let Some(inner) = table.get_mut(last).and_then(toml_edit::Item::as_table_mut) else {
        return Ok(());
    };
    if inner.remove(key).is_none() {
        return Ok(());
    }
    if inner.is_empty() {
        table.remove(last);
    }
    fs::write(&path, document.to_string())
        .map_err(|e| Problem::new(format!("cannot write {}: {e}", path.display())))
}

fn set_item(
    root: &Path,
    section: &[&str],
    key: &str,
    item: toml_edit::Item,
) -> Result<(), Problem> {
    let path = root.join(CONFIG_FILE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => sample_config(),
        Err(e) => return Err(Problem::new(format!("cannot read {}: {e}", path.display()))),
    };
    let mut document: toml_edit::DocumentMut = text
        .parse()
        .map_err(|e| Problem::new(format!("{} is not valid: {e}", path.display())))?;
    let mut table = document.as_table_mut();
    for (depth, name) in section.iter().enumerate() {
        let item = table.entry(name).or_insert_with(|| {
            let mut new = toml_edit::Table::new();
            // `[sites]` itself has no keys: only `[sites.shop]` is written.
            new.set_implicit(depth + 1 < section.len());
            toml_edit::Item::Table(new)
        });
        table = item.as_table_mut().ok_or_else(|| {
            Problem::new(format!("{name} in {} is not a section", path.display()))
        })?;
    }
    table[key] = item;
    let new = document.to_string();
    toml::from_str::<Config>(&new).map_err(|e| {
        Problem::new(format!(
            "the change would make {} invalid: {e}",
            path.display()
        ))
    })?;
    fs::write(&path, new).map_err(|e| Problem::new(format!("cannot write {}: {e}", path.display())))
}

/// The version in a folder name: `php-8.3.30-Win32-vs16-x64` gives `8.3.30`.
pub fn folder_version(name: &str) -> Option<String> {
    let start = name.find(|c: char| c.is_ascii_digit())?;
    let version: String = name[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    Some(version.trim_end_matches('.').to_owned())
}

/// A version or folder as part of a program or log name: `8.3`, or the
/// version in the folder's name (`php-8.3.30-Win32-vs16-x64` gives `8.3.30`).
/// The name a PHP pool's workers go by before their number: `php`, or
/// `php-8.3` for a pool a site asked for.
fn php_label(pool: &Pool) -> String {
    if pool.wanted.is_empty() {
        "php".to_owned()
    } else {
        format!("php-{}", label(&pool.wanted))
    }
}

fn label(wanted: &str) -> String {
    let last = wanted
        .rsplit(['/', '\\'])
        .find(|p| !p.is_empty())
        .unwrap_or(wanted);
    let last = if wanted.contains(['/', '\\', ':']) {
        folder_version(last)
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| last.to_owned())
    } else {
        last.to_owned()
    };
    last.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

/// The page earlier versions put in a new `www/` folder; an unchanged copy
/// is removed so that the landing page shows. Kept byte for byte as those
/// versions wrote it, the earlier variable name included.
const START_PAGE: &str = r#"<?php
$port = (int) (getenv('YANKHARA_DATABASE_PORT') ?: 3306);
if (function_exists('mysqli_report')) { mysqli_report(MYSQLI_REPORT_OFF); }
$db = function_exists('mysqli_connect') ? @mysqli_connect('127.0.0.1', 'root', '', '', $port) : false;
?><!doctype html>
<meta charset="utf-8">
<title>It works</title>
<style>body{font:16px system-ui,sans-serif;margin:4rem auto;max-width:36rem;padding:0 1rem}</style>
<h1>It works</h1>
<p>PHP <?= PHP_VERSION ?></p>
<p>Database: <?= $db ? htmlspecialchars(mysqli_get_server_info($db)) : 'not reachable' ?></p>
<p>Put your sites in this folder.</p>
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_file_means_the_defaults() {
        let config: Config = toml::from_str("").unwrap();
        assert_eq!(config.apache.port, 80);
        assert_eq!(config.database.port, 3306);
        assert_eq!(config.php.workers, 4);
    }

    #[test]
    fn the_sample_parses_to_the_defaults() {
        let config: Config = toml::from_str(SAMPLE_CONFIG).unwrap();
        let defaults = Config::default();
        assert_eq!(config.apache.port, defaults.apache.port);
        assert_eq!(config.php.port, defaults.php.port);
        assert_eq!(config.www, defaults.www);
    }

    #[test]
    fn a_section_without_a_port_keeps_the_default() {
        let config: Config =
            toml::from_str("[apache]\nhome = \"x\"\n[database]\nhome = \"y\"").unwrap();
        assert_eq!(config.apache.port, 80);
        assert_eq!(config.database.port, 3306);
    }

    #[test]
    fn a_new_stack_lists_what_it_must_install() {
        let root = std::env::temp_dir().join(format!("haskone-missing-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(CONFIG_FILE), "").unwrap();
        let names = |stack: &Stack| {
            stack
                .missing_installs()
                .into_iter()
                .map(|(id, _)| id)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            names(&Stack::load(&root).unwrap()),
            ["apache", "php", "mariadb"]
        );

        // Installed, turned off, or set to a folder of its own: not offered.
        fs::create_dir_all(root.join("bin/apache/2.4.66/bin")).unwrap();
        fs::write(
            root.join(format!(
                "bin/apache/2.4.66/bin/httpd{}",
                std::env::consts::EXE_SUFFIX
            )),
            "",
        )
        .unwrap();
        fs::write(
            root.join(CONFIG_FILE),
            "[php]\nenabled = false\n[database]\nhome = \"D:/elsewhere\"\n",
        )
        .unwrap();
        assert!(names(&Stack::load(&root).unwrap()).is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn lists_the_programs_a_start_runs() {
        let root = std::env::temp_dir().join(format!("haskone-programs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join(CONFIG_FILE),
            "[apache]\nport = 8080\n[php]\nport = 9100\nworkers = 2\n[database]\nport = 3307\n\
             [[workers]]\nname = \"queue\"\ncommand = \"php artisan queue:work\"\n",
        )
        .unwrap();
        let stack = Stack::load(&root).unwrap();
        assert_eq!(
            stack.programs(),
            vec![
                ("php-1".to_owned(), Some(9100)),
                ("php-2".to_owned(), Some(9101)),
                ("database".to_owned(), Some(3307)),
                ("apache".to_owned(), Some(8080)),
                ("worker-queue".to_owned(), None),
            ]
        );
        assert_eq!(stack.web_ports(), Some((8080, Some(443))));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn settings_change_in_place_and_keep_comments() {
        let root = std::env::temp_dir().join(format!("haskone-set-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(CONFIG_FILE), SAMPLE_CONFIG).unwrap();
        set_setting(&root, &["php"], "home", "bin/php/php-8.4.29").unwrap();
        set_setting(&root, &["sites", "shop"], "php", "8.3").unwrap();
        let text = fs::read_to_string(root.join(CONFIG_FILE)).unwrap();
        assert!(text.contains(" stack settings."));
        assert!(text.contains("[sites.shop]\nphp = \"8.3\""), "{text}");
        assert!(!text.contains("[sites]\n"), "{text}");
        let stack = Stack::load(&root).unwrap();
        assert_eq!(stack.config.php.home, PathBuf::from("bin/php/php-8.4.29"));
        assert_eq!(stack.config.sites["shop"].php, "8.3");
        assert!(set_setting(&root, &["php"], "workers", "many").is_err());
        set_number(&root, &["apache"], "port", 8080).unwrap();
        assert_eq!(Stack::load(&root).unwrap().config.apache.port, 8080);
        assert!(set_number(&root, &["apache"], "port", 70000).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn studio_is_read_under_its_new_name_and_its_old_one() {
        let old: Config = toml::from_str("[gui]\nexe = 'D:/Apps/Gui/Gui.exe'\n").unwrap();
        let new: Config = toml::from_str("[studio]\nexe = 'D:/Apps/Gui/Gui.exe'\n").unwrap();
        assert_eq!(old.gui.exe, PathBuf::from("D:/Apps/Gui/Gui.exe"));
        assert_eq!(new.gui.exe, old.gui.exe);
        let editors: Config =
            toml::from_str("[editors.fleet]\nname = 'Fleet'\nexe = 'fleet.exe'\n").unwrap();
        assert_eq!(editors.editors["fleet"].name, "Fleet");
        assert!(toml::from_str::<Config>(&SAMPLE_CONFIG.replace("# [studio]", "[studio]")).is_ok());
    }

    #[test]
    fn clearing_a_sites_php_drops_its_empty_section_and_keeps_the_rest() {
        let root = std::env::temp_dir().join(format!("haskone-clear-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(CONFIG_FILE), SAMPLE_CONFIG).unwrap();
        set_setting(&root, &["sites", "store"], "php", "8.3").unwrap();
        set_setting(&root, &["sites", "blog"], "php", "8.2").unwrap();
        clear_setting(&root, &["sites", "store"], "php").unwrap();
        let text = fs::read_to_string(root.join(CONFIG_FILE)).unwrap();
        assert!(!text.contains("[sites.store]"), "{text}");
        assert!(text.contains("[sites.blog]\nphp = \"8.2\""), "{text}");
        assert!(text.contains(" stack settings."));
        let stack = Stack::load(&root).unwrap();
        assert!(!stack.config.sites.contains_key("store"));
        assert_eq!(stack.site_php_home("store"), None);
        // Nothing to clear, or no such section, leaves the file as it is.
        clear_setting(&root, &["sites", "store"], "php").unwrap();
        clear_setting(&root, &["sites", "none"], "php").unwrap();
        assert_eq!(fs::read_to_string(root.join(CONFIG_FILE)).unwrap(), text);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn each_php_a_site_asks_for_gets_a_pool_on_the_next_ports() {
        let stack = Stack {
            root: PathBuf::from("."),
            config: toml::from_str(
                "[php]\nport = 9100\nworkers = 2\n[sites.a]\nphp = \"8.3\"\n[sites.b]\nphp = \"8.3\"\n[sites.c]\nphp = \"8.2\"\n[sites.d]\n",
            )
            .unwrap(),
            owner: "Test".into(),
        };
        let pools = stack.pools();
        let summary: Vec<(&str, &str, Vec<u16>)> = pools
            .iter()
            .map(|p| (p.name.as_str(), p.wanted.as_str(), p.ports.clone()))
            .collect();
        assert_eq!(
            summary,
            [
                ("php", "", vec![9100, 9101]),
                ("php1", "8.2", vec![9102, 9103]),
                ("php2", "8.3", vec![9104, 9105]),
            ]
        );
        assert_eq!(stack.site_pool(&pools, "a").unwrap().name, "php2");
        assert_eq!(stack.site_pool(&pools, "d").unwrap().name, "php");
        assert_eq!(stack.site_pool(&pools, "unknown").unwrap().name, "php");
    }

    #[test]
    fn finds_a_sites_php_by_version_beside_the_configured_one() {
        let root = std::env::temp_dir().join(format!("haskone-sitephp-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let laragon = root.join("laragon/bin/php");
        for name in ["php-8.3.30-Win32-vs16-x64", "php-8.4.12-nts-Win32-vs17-x64"] {
            let exe = laragon
                .join(name)
                .join("php-cgi")
                .with_extension(std::env::consts::EXE_EXTENSION);
            fs::create_dir_all(exe.parent().unwrap()).unwrap();
            fs::write(exe, "").unwrap();
        }
        let stack = Stack {
            root: root.clone(),
            config: toml::from_str(
                "[php]\nhome = \"laragon/bin/php/php-8.4.12-nts-Win32-vs17-x64\"",
            )
            .unwrap(),
            owner: "Test".into(),
        };
        let found = stack.php_install("8.3").unwrap();
        assert!(found.home.ends_with("php-8.3.30-Win32-vs16-x64"));
        let missing = stack.php_install("7.4").err().unwrap();
        assert!(missing.message.contains("haskone-dev install php 7.4"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn folder_versions() {
        assert_eq!(
            folder_version("php-8.3.30-Win32-vs16-x64").as_deref(),
            Some("8.3.30")
        );
        assert_eq!(folder_version("mariadb-12.3.4").as_deref(), Some("12.3.4"));
        assert_eq!(folder_version("Apache24"), Some("24".into()));
        assert_eq!(label("8.3"), "8.3");
        assert_eq!(label("C:\\php\\php-8.2"), "8.2");
        assert_eq!(
            label("D:/laragon/bin/php/php-8.3.30-Win32-vs16-x64"),
            "8.3.30"
        );
        assert_eq!(label("D:/php/custom"), "custom");
    }

    #[test]
    fn unknown_settings_are_errors() {
        assert!(toml::from_str::<Config>("[apache]\nprot = 8080").is_err());
    }

    #[test]
    fn newest_version_sorts_first() {
        let mut names = vec!["php-8.9.1", "php-8.10.0", "php-8.3.30"];
        names.sort_by(|a, b| compare_versions(b, a));
        assert_eq!(names, ["php-8.10.0", "php-8.9.1", "php-8.3.30"]);
    }

    #[test]
    fn lists_php_extensions() {
        let dir = std::env::temp_dir().join(format!("haskone-ext-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for name in ["php_curl.dll", "php_opcache.dll", "readme.txt"] {
            fs::write(dir.join(name), "").unwrap();
        }
        let mut found = extensions(&dir);
        found.sort();
        assert_eq!(found, ["curl", "opcache"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn ports_follow_the_settings() {
        let stack = Stack {
            root: PathBuf::from("."),
            config: toml::from_str(
                "[php]\nport = 9000\nworkers = 2\n[database]\nenabled = false\n[nginx]\nenabled = true\nport = 8080\nhttps_port = 0",
            )
            .unwrap(),
            owner: "Test".into(),
        };
        let ports: Vec<u16> = stack.ports().into_iter().map(|(p, _)| p).collect();
        assert_eq!(ports, [80, 443, 8080, 9000, 9001]);
    }

    #[test]
    fn a_missing_install_says_where_to_put_it() {
        let root = std::env::temp_dir().join(format!("haskone-stack-{}", std::process::id()));
        let stack = Stack {
            root: root.clone(),
            config: Config::default(),
            owner: "Test".into(),
        };
        let problem = stack
            .install("apache", Path::new(""), &["bin/httpd"])
            .err()
            .unwrap();
        assert!(problem.message.contains("Apache is not installed"));
        assert!(problem.message.contains("enabled = false"));
        let finding = problem.finding.expect("a finding with an action");
        assert_eq!(
            finding.actions,
            vec![Action::Install {
                service: "apache".into(),
                name: "Apache".into()
            }]
        );
    }
}
