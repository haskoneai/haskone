//! Service catalog: data files that describe each service (Apache, Nginx,
//! PHP, MariaDB, ...) and its downloadable versions (docs/project/phase-1-plan.md,
//! section 5). Entries are data, so contributors add services and versions
//! without changing Rust code.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;

/// What a service is for; decides where it appears in the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Web,
    Language,
    Database,
    Cache,
    Tool,
    /// AI routers and model servers (FreeLLMAPI).
    Ai,
}

/// One catalog file, such as `catalog/nginx.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Service {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    /// The folder under `bin/` its versions go to, which is also the
    /// `haskone.toml` section that uses them. Empty: the id. MariaDB and
    /// MySQL share `database`.
    #[serde(default)]
    pub folder: String,
    /// The program, relative to an installed version's folder and without
    /// the system's extension (`bin/httpd`, `php-cgi`).
    pub exe: String,
    #[serde(default)]
    pub ports: Vec<u16>,
    pub versions: Vec<Version>,
    /// How the supervisor runs it. The stack's own servers are set up by
    /// `crate::stack`; this is for services added later.
    pub run: Option<Run>,
}

impl Service {
    /// The folder under `bin/` its versions go to.
    pub fn folder(&self) -> &str {
        if self.folder.is_empty() {
            &self.id
        } else {
            &self.folder
        }
    }

    /// The newest version, by the numbers in it.
    pub fn newest(&self) -> &Version {
        self.versions
            .iter()
            .max_by(|a, b| compare_versions(&a.version, &b.version))
            .expect("a parsed service lists versions")
    }

    /// The version named `wanted` exactly, else the newest one it is a
    /// prefix of (`8.4` finds `8.4.29`, not `8.40.1`).
    pub fn find(&self, wanted: &str) -> Option<&Version> {
        if let Some(exact) = self.versions.iter().find(|v| v.version == wanted) {
            return Some(exact);
        }
        self.versions
            .iter()
            .filter(|v| version_matches(&v.version, wanted))
            .max_by(|a, b| compare_versions(&a.version, &b.version))
    }
}

/// Whether `version` is `wanted` or starts with it followed by a dot.
pub fn version_matches(version: &str, wanted: &str) -> bool {
    version == wanted
        || version
            .strip_prefix(wanted)
            .is_some_and(|rest| rest.starts_with('.'))
}

/// Orders versions, or folder names with versions in them, by their
/// numbers: `php-8.10` after `php-8.9`.
pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let numbers = |s: &str| -> Vec<u64> {
        s.split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .filter_map(|p| p.parse().ok())
            .collect()
    };
    numbers(a).cmp(&numbers(b)).then_with(|| a.cmp(b))
}

/// One version and its downloads, keyed by target (`windows-x64`,
/// `macos-arm64`, `linux-x64`, ...).
#[derive(Debug, Clone, Deserialize)]
pub struct Version {
    pub version: String,
    #[serde(flatten)]
    pub downloads: BTreeMap<String, Download>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Download {
    pub url: String,
    /// Other addresses of the same file, tried in order when `url` fails
    /// (PHP moves superseded releases to an archive folder).
    #[serde(default)]
    pub mirrors: Vec<String>,
    /// Lowercase hex SHA-256 of the archive, checked before unpacking.
    pub sha256: String,
    /// Path of the executable inside the archive. It ends with the service's
    /// `exe`; what comes before is the folder that is unpacked ([`Download::root`]).
    pub entry: String,
}

impl Download {
    /// Every address of the file, `url` first.
    pub fn urls(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.url.as_str()).chain(self.mirrors.iter().map(String::as_str))
    }

    /// Whether the download is a ZIP to unpack; otherwise it is the program
    /// itself (`composer.phar`), copied into the install folder as it is.
    pub fn is_archive(&self) -> bool {
        self.file_name().to_ascii_lowercase().ends_with(".zip")
    }

    /// The archive's file name, from its address.
    pub fn file_name(&self) -> &str {
        self.url.rsplit('/').next().unwrap_or(&self.url)
    }

    /// The folder inside the archive that becomes the install folder:
    /// `entry` without the service's `exe` (`Apache24/` for
    /// `Apache24/bin/httpd.exe`; empty when the archive holds it at the top).
    pub fn root(&self, exe: &str) -> Option<String> {
        let entry = self.entry.replace('\\', "/");
        let stem = entry.strip_suffix(".exe").unwrap_or(&entry).to_owned();
        stem.strip_suffix(exe).map(str::to_owned)
    }
}

/// How the supervisor starts, checks and stops the service. Arguments may use
/// `{root}` (the version's install folder) and `{config}` (its generated
/// configuration folder).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    #[serde(default)]
    pub args: Vec<String>,
    pub ready: Option<Ready>,
    pub stop: Option<Stop>,
    #[serde(default)]
    pub logs: Vec<String>,
}

/// When the service counts as started.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ready {
    /// Accepting TCP connections on this port.
    pub tcp: Option<u16>,
}

/// How to stop the service gracefully before it is ended.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stop {
    #[serde(default)]
    pub args: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Parse(String),
    Invalid { service: String, problem: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(message) => write!(f, "catalog file does not parse: {message}"),
            Self::Invalid { service, problem } => write!(f, "catalog entry {service}: {problem}"),
        }
    }
}

impl std::error::Error for Error {}

/// The catalog that ships inside the program, so that it is covered by the
/// program's own signature. Each file is checked by a test.
const BUILTIN: &[(&str, &str)] = &[
    ("apache", include_str!("../catalog/apache.toml")),
    ("nginx", include_str!("../catalog/nginx.toml")),
    ("php", include_str!("../catalog/php.toml")),
    ("mariadb", include_str!("../catalog/mariadb.toml")),
    // After MariaDB, so that `database` still finds MariaDB.
    ("mysql", include_str!("../catalog/mysql.toml")),
    ("node", include_str!("../catalog/node.toml")),
    ("phpmyadmin", include_str!("../catalog/phpmyadmin.toml")),
    ("composer", include_str!("../catalog/composer.toml")),
    ("freellmapi", include_str!("../catalog/freellmapi.toml")),
    ("llamacpp", include_str!("../catalog/llamacpp.toml")),
];

/// The program `exe` (a catalog service's) in the install folder `home`:
/// with the system's extension, unless it names its own (`index.php`,
/// `composer.phar`).
pub fn program(home: &std::path::Path, exe: &str) -> std::path::PathBuf {
    let path = home.join(exe);
    if std::path::Path::new(exe).extension().is_some() {
        path
    } else {
        path.with_extension(std::env::consts::EXE_EXTENSION)
    }
}

/// The catalog id of the AI router (FreeLLMAPI, `crate::freellmapi`).
pub const AI_ROUTER: &str = "freellmapi";
/// What the command line calls it; the id above names its folders in
/// existing stacks and stays.
pub const AI_ROUTER_SHOWN: &str = "ai";

/// A service's id as the command line shows it.
pub fn shown_id(id: &str) -> &str {
    if id == AI_ROUTER { AI_ROUTER_SHOWN } else { id }
}

/// The name the interface gives the AI router: the product's own.
pub fn ai_router_name() -> String {
    format!("{} AI", haskone_brand::PRODUCT_NAME)
}

/// The built-in catalog. A file that does not parse is a build defect, which
/// the tests catch; it is left out here rather than stopping the program.
pub fn builtin() -> Vec<Service> {
    BUILTIN
        .iter()
        .filter_map(|(_, text)| parse(text).ok())
        .map(|mut service| {
            // The AI router carries the product's name (credited upstream
            // where it is described).
            if service.id == AI_ROUTER {
                service.name = ai_router_name();
            }
            service
        })
        .collect()
}

/// The catalog's service `id`, or the one that installs into folder `id`
/// (`database` finds MariaDB).
pub fn find<'a>(services: &'a [Service], id: &str) -> Option<&'a Service> {
    let id = if id == AI_ROUTER_SHOWN { AI_ROUTER } else { id };
    services
        .iter()
        .find(|s| s.id == id)
        .or_else(|| services.iter().find(|s| s.folder() == id))
}

/// The folder name an installed version gets: `<id>-<version>`.
pub fn install_name(service: &Service, version: &Version) -> String {
    format!("{}-{}", service.id, version.version)
}

/// Parses and validates one catalog file.
pub fn parse(text: &str) -> Result<Service, Error> {
    let service: Service = toml::from_str(text).map_err(|e| Error::Parse(e.to_string()))?;
    validate(&service)?;
    Ok(service)
}

fn validate(service: &Service) -> Result<(), Error> {
    let invalid = |problem: String| Error::Invalid {
        service: service.id.clone(),
        problem,
    };
    let plain = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    };
    if !plain(&service.id) {
        return Err(invalid(
            "id must be letters, digits, '-', '_' or '.'".into(),
        ));
    }
    if !service.folder.is_empty() && !plain(&service.folder) {
        return Err(invalid(
            "folder must be letters, digits, '-', '_' or '.'".into(),
        ));
    }
    let exe = service.exe.replace('\\', "/");
    if exe.is_empty() || exe.starts_with('/') || exe.split('/').any(|p| p.is_empty() || p == "..") {
        return Err(invalid("exe must be a relative path".into()));
    }
    if service.versions.is_empty() {
        return Err(invalid("lists no versions".into()));
    }
    for version in &service.versions {
        if !plain(&version.version) {
            return Err(invalid(format!(
                "version {:?} is not plain text",
                version.version
            )));
        }
        if version.downloads.is_empty() {
            return Err(invalid(format!(
                "version {} has no downloads",
                version.version
            )));
        }
        for (target, download) in &version.downloads {
            let at = format!("version {} for {target}", version.version);
            if download.urls().any(|url| !url.starts_with("https://")) {
                return Err(invalid(format!("{at}: download must use https")));
            }
            if download
                .mirrors
                .iter()
                .any(|m| !m.ends_with(download.file_name()))
            {
                return Err(invalid(format!("{at}: a mirror must name the same file")));
            }
            let hex = download.sha256.len() == 64
                && download
                    .sha256
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
            if !hex {
                return Err(invalid(format!(
                    "{at}: sha256 must be 64 lowercase hex digits"
                )));
            }
            let entry = download.entry.replace('\\', "/");
            if entry.is_empty() || entry.starts_with('/') || entry.split('/').any(|p| p == "..") {
                return Err(invalid(format!(
                    "{at}: entry must be a relative path inside the archive"
                )));
            }
            if download.root(&exe).is_none() {
                return Err(invalid(format!("{at}: entry must end with {exe}")));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NGINX: &str = r#"
id = "nginx"
name = "Nginx"
kind = "web"
exe = "nginx"
ports = [80, 443]

[[versions]]
version = "1.29.3"
[versions.windows-x64]
url = "https://nginx.org/download/nginx-1.29.3.zip"
sha256 = "0000000000000000000000000000000000000000000000000000000000000000"
entry = "nginx-1.29.3/nginx.exe"

[run]
args = ["-p", "{root}", "-c", "{config}/nginx.conf"]
ready = { tcp = 80 }
stop = { args = ["-s", "quit"] }
logs = ["{root}/logs/error.log"]
"#;

    #[test]
    fn parses_the_plan_example() {
        let service = parse(NGINX).unwrap();
        assert_eq!(service.kind, Kind::Web);
        assert_eq!(service.ports, [80, 443]);
        let download = &service.versions[0].downloads["windows-x64"];
        assert_eq!(download.entry, "nginx-1.29.3/nginx.exe");
        assert_eq!(
            download.root(&service.exe).as_deref(),
            Some("nginx-1.29.3/")
        );
        assert_eq!(download.file_name(), "nginx-1.29.3.zip");
        let run = service.run.as_ref().unwrap();
        assert_eq!(run.ready.as_ref().unwrap().tcp, Some(80));
        assert_eq!(service.folder(), "nginx");
    }

    #[test]
    fn rejects_an_entry_that_is_not_the_program() {
        let text = NGINX.replace("nginx-1.29.3/nginx.exe", "nginx-1.29.3/readme.txt");
        assert!(matches!(parse(&text), Err(Error::Invalid { .. })));
    }

    #[test]
    fn rejects_a_mirror_of_another_file() {
        let text = NGINX.replace(
            "entry = \"nginx-1.29.3/nginx.exe\"",
            "entry = \"nginx-1.29.3/nginx.exe\"\nmirrors = [\"https://example.org/other.zip\"]",
        );
        assert!(matches!(parse(&text), Err(Error::Invalid { .. })));
    }

    #[test]
    fn the_builtin_catalog_is_valid() {
        for (name, text) in BUILTIN {
            let service = parse(text).unwrap_or_else(|e| panic!("catalog/{name}.toml: {e}"));
            assert_eq!(service.id, *name);
            for version in &service.versions {
                assert!(
                    version.downloads.contains_key("windows-x64"),
                    "{name} {} has no windows-x64 download",
                    version.version
                );
            }
        }
        assert_eq!(builtin().len(), BUILTIN.len());
        let services = builtin();
        assert_eq!(find(&services, "database").unwrap().id, "mariadb");
    }

    #[test]
    fn versions_match_by_whole_numbers() {
        assert!(version_matches("8.4.29", "8.4"));
        assert!(version_matches("8.4.29", "8.4.29"));
        assert!(!version_matches("8.40.1", "8.4"));
        assert!(!version_matches("8.4.29", "8.4.2"));
    }

    #[test]
    fn rejects_plain_http_downloads() {
        let text = NGINX.replace("https://nginx.org", "http://nginx.org");
        assert!(matches!(parse(&text), Err(Error::Invalid { .. })));
    }

    #[test]
    fn rejects_bad_checksums() {
        let text = NGINX.replace(&"0".repeat(64), "abc");
        assert!(matches!(parse(&text), Err(Error::Invalid { .. })));
    }

    #[test]
    fn rejects_entries_outside_the_archive() {
        let text = NGINX.replace("nginx-1.29.3/nginx.exe", "../../Windows/evil.exe");
        assert!(matches!(parse(&text), Err(Error::Invalid { .. })));
    }

    #[test]
    fn rejects_unknown_fields() {
        let text = NGINX.replace("kind = \"web\"", "kind = \"web\"\nrun_as_admin = true");
        assert!(matches!(parse(&text), Err(Error::Parse(_))));
    }
}
