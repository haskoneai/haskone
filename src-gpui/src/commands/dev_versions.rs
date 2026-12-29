//! The server versions on the Localhost page: which versions of PHP,
//! Apache, Nginx and MariaDB the stack has, which one each runs, and an
//! install under way, read with `haskone_core::versions`. Installing,
//! switching and removing go through the `haskone-dev` command line, as
//! every other change to the stack does (`dev_stack`).

use std::path::Path;

use haskone_core::catalog;
use haskone_core::install;
use haskone_core::stack::Stack;
use haskone_core::versions::{self, Mark};

use super::dev_stack::{CLI, launch, root, run_cli};
use crate::dev_page::DevSite;
pub use crate::dev_page::{DevInstall, DevService, DevVersion, DevVersionAction};
use crate::native_runtime::Host;

fn state(mark: Mark) -> &'static str {
    match mark {
        Mark::InUse => "inUse",
        Mark::Installed => "installed",
        Mark::Available => "available",
        Mark::NotForThisSystem => "notForThisSystem",
    }
}

/// Every catalog server of the stack with its versions. An install whose
/// command line has ended without saying why (closed, or the machine
/// restarted) is forgotten, so the page never waits on it. Each site is
/// told which installed PHP it runs (`DevSite::php_version`).
pub(super) fn services(root: &Path, stack: &Stack, sites: &mut [DevSite]) -> Vec<DevService> {
    let platform = haskone_platform::current();
    let alive = |pid: u32| {
        platform
            .process_path(pid)
            .ok()
            .flatten()
            .is_some_and(|path| {
                path.file_name()
                    .is_some_and(|n| n.eq_ignore_ascii_case(CLI))
            })
    };
    let listed = versions::list(stack, &catalog::builtin(), &install::target());
    if let Some(php) = listed.iter().find(|service| service.folder == "php") {
        site_php_versions(stack, php, sites);
    }
    listed
        .into_iter()
        .map(|service| {
            let installing = versions::read_progress(root, &service.id).and_then(|progress| {
                if progress.error.is_none() && !alive(progress.pid) {
                    versions::clear_progress(root, &service.id);
                    return None;
                }
                Some(DevInstall {
                    version: progress.version,
                    done: progress.done,
                    total: progress.total,
                    error: progress.error,
                })
            });
            DevService {
                versions: service
                    .rows
                    .iter()
                    .map(|row| DevVersion {
                        name: row.name().to_owned(),
                        state: state(row.mark).to_owned(),
                    })
                    .collect(),
                elsewhere: service
                    .elsewhere
                    .map(|path| path.display().to_string())
                    .unwrap_or_default(),
                id: service.id,
                name: service.name,
                enabled: service.enabled,
                installing,
            }
        })
        .collect()
}

/// Names, for each site with its own PHP, the row of `bin/php/` it runs.
fn site_php_versions(stack: &Stack, php: &versions::ServiceVersions, sites: &mut [DevSite]) {
    let bin = stack.path("bin").join(&php.folder);
    for site in sites {
        let home = stack.site_php_home(&site.name);
        site.php_missing = !site.php.trim().is_empty() && home.is_none();
        site.php_version = home
            .and_then(|home| {
                php.rows.iter().find(|row| {
                    row.folder
                        .as_deref()
                        .is_some_and(|folder| versions::same(&bin.join(folder), &home))
                })
            })
            .map(|row| row.name().to_owned())
            .unwrap_or_default();
    }
}

/// A service id or version as the page sends it: what the catalog and
/// `bin/` folder names are made of, so nothing reads as an option.
pub(super) fn plain(word: &str) -> bool {
    !word.is_empty()
        && !word.starts_with('-')
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-+".contains(c))
}

pub fn dev_stack_version(
    host: &Host,
    action: DevVersionAction,
    service: &str,
    version: &str,
) -> Result<String, String> {
    if !plain(service) || !plain(version) {
        return Err(argus_core::tr!("app.invalidRequest"));
    }
    let root = root(host)?;
    match action {
        DevVersionAction::Install => {
            // Forget a failed install's reason; the command line writes its
            // own progress as soon as it starts, and the page bridges the
            // moment before that (`nav.stack_installing`).
            versions::clear_progress(&root, service);
            launch(&root, &["install", service, version]).map(|()| String::new())
        }
        DevVersionAction::Use => run_cli(&root, &["use", service, version]),
        DevVersionAction::Remove => run_cli(&root, &["remove", service, version]),
    }
}

/// Gives a site its own PHP version, or the stack's again (`None`), with
/// `haskone-dev use php <version> --site <name>`.
pub fn dev_site_php(host: &Host, site: &str, version: Option<&str>) -> Result<String, String> {
    let version = version.unwrap_or("default");
    if !plain(site) || !plain(version) {
        return Err(argus_core::tr!("app.invalidRequest"));
    }
    let root = root(host)?;
    run_cli(&root, &["use", "php", version, "--site", site])
}

/// Runs a site as a Node app with the stack (`haskone-dev app <site> on`,
/// which picks the command and a free port), or serves its folder again.
pub fn dev_site_app(host: &Host, site: &str, on: bool) -> Result<String, String> {
    if !plain(site) {
        return Err(argus_core::tr!("app.invalidRequest"));
    }
    let root = root(host)?;
    run_cli(&root, &["app", site, if on { "on" } else { "off" }])
}

#[cfg(test)]
mod tests {
    use super::{DevService, DevVersionAction, plain};

    #[test]
    fn takes_only_plain_names_from_the_page() {
        assert!(plain("php"));
        assert!(plain("8.4.29"));
        assert!(plain("httpd-2.4.66-260223-Win64-VS18"));
        assert!(!plain(""));
        assert!(!plain("--root"));
        assert!(!plain("8.4 --site x"));
        assert!(!plain("..\\..\\x"));
    }

    #[test]
    fn reads_a_service_with_missing_fields() {
        let service: DevService =
            serde_json::from_str(r#"{"id":"php","versions":[{"name":"8.4.29","state":"inUse"}]}"#)
                .unwrap();
        assert_eq!(service.versions[0].state, "inUse");
        assert!(service.installing.is_none());
        let action: DevVersionAction = serde_json::from_str(r#""remove""#).unwrap();
        assert_eq!(action, DevVersionAction::Remove);
    }
}
