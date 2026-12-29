//! Which versions of each catalog server a stack has in `bin/`, which one
//! each server runs, and an install under way. The command line's
//! `versions` prints this, and the app's Localhost page shows it; an
//! install reports its progress in `run/install-<service>.json` so the page
//! can follow one the command line runs in the background.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::catalog::{self, Service};
use crate::install;
use crate::stack::Stack;

/// What a version is to this stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Mark {
    /// The install the server runs.
    InUse,
    /// In `bin/`, not the one that runs.
    Installed,
    /// In the catalog, with a download for this system.
    Available,
    /// In the catalog, with no download for this system.
    NotForThisSystem,
}

/// One version of a server: a catalog version, an install in `bin/` the
/// catalog does not list (unpacked by hand, or older), or both.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The catalog version (`8.4.29`), when the catalog lists it.
    pub version: Option<String>,
    /// The install folder's name in `bin/<folder>/`, when it is installed.
    pub folder: Option<String>,
    pub mark: Mark,
}

impl Row {
    /// What names this version to `install`, `use` and `remove`.
    pub fn name(&self) -> &str {
        self.version
            .as_deref()
            .or(self.folder.as_deref())
            .unwrap_or_default()
    }
}

/// A catalog server and its versions, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceVersions {
    pub id: String,
    pub name: String,
    /// The `bin/` folder and the `haskone.toml` section (`database` for
    /// MariaDB and MySQL).
    pub folder: String,
    /// Whether the stack runs this server at all.
    pub enabled: bool,
    pub rows: Vec<Row>,
    /// The install the server runs when it lies outside `bin/` (a Laragon
    /// folder named by `home`).
    pub elsewhere: Option<PathBuf>,
}

/// The folder a server section runs, as the stack finds it when it starts:
/// `home` when set, else the newest folder in `bin/<folder>/`.
pub fn in_use(stack: &Stack, folder: &str) -> Option<PathBuf> {
    let config = &stack.config;
    let (enabled, home): (bool, &Path) = match folder {
        "apache" => (config.apache.enabled, &config.apache.home),
        "nginx" => (config.nginx.enabled, &config.nginx.home),
        "php" => (config.php.enabled, &config.php.home),
        "database" => (config.database.enabled, &config.database.home),
        // Tools have no section: the newest installed one is used.
        crate::tools::PHPMYADMIN | crate::tools::COMPOSER | "node" => (true, Path::new("")),
        // The newest install runs while its section is on.
        crate::freellmapi::ID => (config.freellmapi.enabled, Path::new("")),
        _ => return None,
    };
    // A server that is off runs nothing.
    if !enabled {
        return None;
    }
    if !home.as_os_str().is_empty() {
        return Some(stack.root.join(home));
    }
    let mut versions: Vec<PathBuf> = fs::read_dir(stack.path("bin").join(folder))
        .ok()?
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .filter(|p| {
            !p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        })
        .collect();
    versions.sort_by(|a, b| catalog::compare_versions(&b.to_string_lossy(), &a.to_string_lossy()));
    versions.into_iter().next()
}

/// Whether two paths name the same folder, however they are spelled.
pub fn same(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Whether a server section is on in `haskone.toml`.
fn enabled(stack: &Stack, folder: &str) -> bool {
    let config = &stack.config;
    match folder {
        "apache" => config.apache.enabled,
        "nginx" => config.nginx.enabled,
        "php" => config.php.enabled,
        "database" => config.database.enabled,
        crate::tools::PHPMYADMIN | crate::tools::COMPOSER | "node" => true,
        crate::freellmapi::ID => config.freellmapi.enabled,
        _ => false,
    }
}

/// Every catalog server with its versions for `target` (`install::target()`):
/// the catalog's, newest first, then installs the catalog does not list.
pub fn list(stack: &Stack, services: &[Service], target: &str) -> Vec<ServiceVersions> {
    services
        .iter()
        .map(|service| {
            let installed = install::installed(&stack.path("bin"), service);
            let running = in_use(stack, service.folder());
            let runs = |path: &Path| running.as_deref().is_some_and(|run| same(path, run));
            let mut versions: Vec<&catalog::Version> = service.versions.iter().collect();
            versions.sort_by(|a, b| catalog::compare_versions(&b.version, &a.version));
            let mut rows: Vec<Row> = versions
                .into_iter()
                .map(|version| {
                    let here = installed
                        .iter()
                        .find(|i| i.version.as_deref() == Some(version.version.as_str()));
                    let mark = match here {
                        Some(i) if runs(&i.path) => Mark::InUse,
                        Some(_) => Mark::Installed,
                        None if !version.downloads.contains_key(target) => Mark::NotForThisSystem,
                        None => Mark::Available,
                    };
                    Row {
                        version: Some(version.version.clone()),
                        folder: here.map(|i| i.name.clone()),
                        mark,
                    }
                })
                .collect();
            // MariaDB and MySQL share `bin/database`: an install named for
            // the other one is listed on its card, not here.
            let theirs = |name: &str| {
                services.iter().any(|other| {
                    other.id != service.id
                        && other.folder() == service.folder()
                        && name.starts_with(&format!("{}-", other.id))
                })
            };
            rows.extend(
                installed
                    .iter()
                    .filter(|i| i.version.is_none() && !theirs(&i.name))
                    .map(|other| Row {
                        version: None,
                        folder: Some(other.name.clone()),
                        mark: if runs(&other.path) {
                            Mark::InUse
                        } else {
                            Mark::Installed
                        },
                    }),
            );
            let bin = stack.path("bin");
            ServiceVersions {
                id: service.id.clone(),
                name: service.name.clone(),
                folder: service.folder().to_owned(),
                enabled: enabled(stack, service.folder()),
                rows,
                elsewhere: running.filter(|run| !run.starts_with(&bin)),
            }
        })
        .collect()
}

/// An install under way, or one that failed, as `install` reports it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    /// The command line process doing the install.
    pub pid: u32,
    pub version: String,
    /// Bytes downloaded so far, and of how many when the server said.
    pub done: u64,
    pub total: Option<u64>,
    /// Why it failed; the file stays until the next install of the server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Where an install of `service` reports its progress.
pub fn progress_path(root: &Path, service: &str) -> PathBuf {
    root.join("run").join(format!("install-{service}.json"))
}

/// Writes the progress whole, so a reader never sees half a file.
pub fn write_progress(root: &Path, service: &str, progress: &Progress) -> std::io::Result<()> {
    let path = progress_path(root, service);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let partial = path.with_extension("json.partial");
    let text = serde_json::to_string(progress).map_err(std::io::Error::other)?;
    fs::write(&partial, text)?;
    fs::rename(&partial, &path)
}

pub fn read_progress(root: &Path, service: &str) -> Option<Progress> {
    let text = fs::read_to_string(progress_path(root, service)).ok()?;
    serde_json::from_str(&text).ok()
}

/// Forgets a finished install's progress.
pub fn clear_progress(root: &Path, service: &str) {
    let _ = fs::remove_file(progress_path(root, service));
}

#[cfg(test)]
mod tests {
    use super::{Mark, Progress, list, read_progress, write_progress};
    use crate::catalog;
    use crate::stack::{self, Stack};
    use std::fs;
    use std::path::PathBuf;

    fn scratch(name: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/tmp/versions-tests")
            .join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn marks_the_newest_install_in_use_and_lists_unknown_folders() {
        let root = scratch("marks");
        fs::write(root.join(stack::CONFIG_FILE), stack::SAMPLE_CONFIG).unwrap();
        let services = catalog::builtin();
        let php = catalog::find(&services, "php").unwrap();
        let mut known: Vec<&str> = php.versions.iter().map(|v| v.version.as_str()).collect();
        known.sort_by(|a, b| catalog::compare_versions(a, b));
        let (older, newer) = (known[0], known[known.len() - 1]);
        for name in [
            format!("php-{older}"),
            format!("php-{newer}"),
            "php-custom".into(),
        ] {
            fs::create_dir_all(root.join("bin/php").join(name)).unwrap();
        }
        let stack = Stack::load(&root).unwrap();
        let all = list(&stack, &services, &crate::install::target());
        let php = all.iter().find(|s| s.id == "php").unwrap();
        let mark = |version: &str| {
            php.rows
                .iter()
                .find(|r| r.version.as_deref() == Some(version))
                .unwrap()
                .mark
        };
        // "php-custom" sorts below the catalog versions by its digits, so
        // the newest catalog install is the one the stack runs.
        assert_eq!(mark(newer), Mark::InUse);
        assert_eq!(mark(older), Mark::Installed);
        let custom = php.rows.iter().find(|r| r.version.is_none()).unwrap();
        assert_eq!(custom.folder.as_deref(), Some("php-custom"));
        assert_eq!(custom.mark, Mark::Installed);
        assert_eq!(custom.name(), "php-custom");
        assert!(php.elsewhere.is_none());
    }

    #[test]
    fn mariadb_and_mysql_list_only_their_own_installs() {
        let root = scratch("database");
        let services = catalog::builtin();
        let newest = |id: &str| {
            let service = catalog::find(&services, id).unwrap();
            catalog::install_name(service, service.newest())
        };
        let (mariadb, mysql) = (newest("mariadb"), newest("mysql"));
        for name in [&mariadb, &mysql] {
            fs::create_dir_all(root.join("bin/database").join(name)).unwrap();
        }
        let config = stack::SAMPLE_CONFIG.replace(
            "port = 3306\nhome = \"\"",
            &format!("port = 3306\nhome = \"bin/database/{mysql}\""),
        );
        assert_ne!(config, stack::SAMPLE_CONFIG);
        fs::write(root.join(stack::CONFIG_FILE), config).unwrap();
        let stack = Stack::load(&root).unwrap();
        let all = list(&stack, &services, &crate::install::target());
        let card = |id: &str| all.iter().find(|s| s.id == id).unwrap();
        for id in ["mariadb", "mysql"] {
            assert!(card(id).rows.iter().all(|r| r.version.is_some()), "{id}");
        }
        let mark = |id: &str| {
            card(id)
                .rows
                .iter()
                .find(|r| r.folder.is_some())
                .unwrap()
                .mark
        };
        assert_eq!(mark("mysql"), Mark::InUse);
        assert_eq!(mark("mariadb"), Mark::Installed);
    }

    #[test]
    fn progress_survives_a_round_trip() {
        let root = scratch("progress");
        let progress = Progress {
            pid: 7,
            version: "8.4.29".into(),
            done: 10,
            total: Some(40),
            error: None,
        };
        write_progress(&root, "php", &progress).unwrap();
        assert_eq!(read_progress(&root, "php"), Some(progress));
        super::clear_progress(&root, "php");
        assert_eq!(read_progress(&root, "php"), None);
    }
}
