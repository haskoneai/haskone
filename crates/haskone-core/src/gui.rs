//! Opening a site in haskone Studio: Gui (<https://github.com/brijr/gui>),
//! an open-source desktop app that previews a running web app and lets the
//! user's own AI coding agent change it by pointing at parts of the page,
//! built under haskone's own name and look (its own project,
//! `haskone-studio`, since 2026-12-27; docs/project/studio.md). An installed
//! Gui stands in where that build is missing.
//!
//! Both take a project folder on their command line (a running one is
//! handed the folder instead of starting twice). The Studio also takes the
//! site's address (`site_argument`) and shows it at once. Gui takes none:
//! there a PHP site needs a start command set once, which keeps running
//! while the preview is open, and the address typed in. Elements can only
//! be picked on `localhost` and `*.localhost` pages, so the address given
//! is the site's `.localhost` one, never `.test`.

use crate::CONFIG_FILE;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::editors::STUDIO_NAME;
use crate::sites::{Site, address};

pub const PROJECT_PAGE: &str = "https://github.com/brijr/gui";

/// Where the Studio is looked for, the first found wins: beside the running
/// program (`Studio\`), its own folder under `%LOCALAPPDATA%\Programs`, in
/// a development build what the Studio project beside this repository built
/// (`<stem>-studio/target`), then an installed Gui.
pub fn usual_places(
    program: Option<&Path>,
    local_app_data: Option<&Path>,
    development: bool,
) -> Vec<PathBuf> {
    let file = format!("{STUDIO_NAME}.exe");
    let mut places = Vec::new();
    if let Some(folder) = program.and_then(Path::parent) {
        places.push(folder.join("Studio").join(&file));
    }
    let programs = local_app_data.map(|dir| dir.join("Programs"));
    places.extend(programs.iter().map(|p| p.join(STUDIO_NAME).join(&file)));
    if development {
        let target = program.and_then(|program| {
            program
                .ancestors()
                .find(|dir| dir.file_name().is_some_and(|name| name == "target"))
        });
        // The Studio's own project beside this repository.
        let project = target
            .and_then(|dir| dir.parent()?.parent())
            .map(|projects| projects.join(studio_project()).join("target"));
        places.extend(project.map(|dir| newest_build(&dir, &file, modified)));
    }
    places.extend(programs.iter().map(|p| p.join("Gui").join("Gui.exe")));
    places
}

/// The folder name of the Studio's project: `<stem>-studio`.
fn studio_project() -> String {
    let stem = haskone_brand::EXE.trim_end_matches(".exe");
    format!("{stem}-studio")
}

fn modified(file: &Path) -> Option<SystemTime> {
    file.metadata().and_then(|m| m.modified()).ok()
}

/// The Studio's build script leaves its build in `app`, or in `next` while the one
/// in `app` is running: the newer of the two.
fn newest_build(
    folder: &Path,
    file: &str,
    modified: impl Fn(&Path) -> Option<SystemTime>,
) -> PathBuf {
    let [app, next] = ["app", "next"].map(|name| folder.join(name).join(file));
    if modified(&next) > modified(&app) {
        next
    } else {
        app
    }
}

/// Whether the program found is the Studio, which takes `site_argument`,
/// and not a Gui in its place.
pub fn is_studio(exe: &Path) -> bool {
    exe.file_stem()
        .is_some_and(|name| name.eq_ignore_ascii_case(STUDIO_NAME))
}

/// The argument that tells the Studio where the project's site runs. It
/// takes only addresses on `localhost` and names under it.
pub fn site_argument(address: &str) -> String {
    format!("--site={address}")
}

/// The argument that tells the Studio where the AI router is, for the
/// product's own AI among its agents.
pub fn router_argument(port: u16) -> String {
    format!("--ai-port={port}")
}

/// The Studio's program: the configured one when set, else the first of the
/// usual places that has it. The error says what to do.
pub fn find(
    configured: Option<&Path>,
    usual: Vec<PathBuf>,
    exists: impl Fn(&Path) -> bool,
) -> Result<PathBuf, String> {
    if let Some(path) = configured {
        return if exists(path) {
            Ok(path.to_owned())
        } else {
            Err(format!(
                "{STUDIO_NAME} is not at {}, the [studio] exe in {CONFIG_FILE}.",
                path.display()
            ))
        };
    }
    usual.into_iter().find(|path| exists(path)).ok_or_else(|| {
        format!(
            "{STUDIO_NAME} is not installed. It is based on Gui, which works in its place: get \
             it from {PROJECT_PAGE}/releases, or set [studio] exe in {CONFIG_FILE} to the program."
        )
    })
}

/// The address to give Gui for a site: its `.localhost` name, over HTTPS
/// when the stack serves it and the certificate authority is trusted (Gui's
/// preview, like any browser, refuses an untrusted certificate), else HTTP.
pub fn preview_address(site: &Site, http: u16, https: Option<u16>, ca_trusted: bool) -> String {
    let host = format!("{}.localhost", site.name);
    match https {
        Some(port) if ca_trusted => address("https", &host, port),
        _ => address("http", &host, http),
    }
}

/// The start command to set in Gui for a site served by this stack.
pub fn start_command(cli: &Path, root: &Path) -> String {
    format!("\"{}\" --root \"{}\" attach", cli.display(), root.display())
}

/// Whether Gui finds a dev server of its own in the folder: it reads only
/// `package.json` scripts. A Laravel site with Vite then starts Vite, whose
/// page is not the PHP site.
pub fn has_node_project(folder: &Path) -> bool {
    folder.join("package.json").is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(name: &str) -> Site {
        Site {
            name: name.into(),
            folder: PathBuf::from("/www").join(name),
            root: PathBuf::from("/www").join(name),
        }
    }

    #[test]
    fn the_studio_comes_before_an_installed_gui() {
        let program = Path::new("/repo/target/debug/served/haskone-dev.exe");
        let studio = format!("{STUDIO_NAME}.exe");
        let project = Path::new("/")
            .join(studio_project())
            .join("target/app")
            .join(&studio);
        let places = usual_places(Some(program), Some(Path::new("/l")), true);
        assert_eq!(
            places[0],
            Path::new("/repo/target/debug/served/Studio").join(&studio)
        );
        assert!(places.contains(&project), "{places:?}");
        assert!(
            !places
                .iter()
                .any(|place| place.starts_with("/repo/target/studio"))
        );
        assert_eq!(
            places.last(),
            Some(&PathBuf::from("/l/Programs/Gui/Gui.exe"))
        );
        let released = usual_places(Some(program), Some(Path::new("/l")), false);
        assert!(!released.contains(&project));
        assert!(usual_places(None, None, true).is_empty());
    }

    #[test]
    fn the_newer_of_two_builds_is_opened() {
        let folder = Path::new("/haskone-studio/target");
        let at = |secs| SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(secs);
        let pick = |app: Option<u64>, next: Option<u64>| {
            let found = newest_build(folder, "S.exe", |path| {
                if path.starts_with(folder.join("app")) {
                    app
                } else {
                    next
                }
                .map(at)
            });
            found.strip_prefix(folder).unwrap().to_owned()
        };
        assert_eq!(pick(Some(1), Some(2)), Path::new("next/S.exe"));
        assert_eq!(pick(None, Some(2)), Path::new("next/S.exe"));
        assert_eq!(pick(Some(3), Some(2)), Path::new("app/S.exe"));
        assert_eq!(pick(None, None), Path::new("app/S.exe"));
    }

    #[test]
    fn only_the_studio_is_given_the_address() {
        assert!(is_studio(
            &Path::new("/x").join(format!("{STUDIO_NAME}.exe"))
        ));
        assert!(!is_studio(Path::new("/x/Gui.exe")));
        assert_eq!(
            site_argument("http://shop.localhost/"),
            "--site=http://shop.localhost/"
        );
    }

    #[test]
    fn a_configured_program_wins_and_a_missing_one_is_named() {
        let first = PathBuf::from("/usual/Studio.exe");
        let gui = PathBuf::from("/usual/Gui.exe");
        let usual = vec![first.clone(), gui.clone()];
        let set = Path::new("/mine/Gui.exe");
        assert_eq!(find(Some(set), usual.clone(), |_| true), Ok(set.to_owned()));
        let missing = find(Some(set), usual.clone(), |p| p != set).unwrap_err();
        assert!(missing.contains(&set.display().to_string()));
        assert_eq!(find(None, usual.clone(), |_| true), Ok(first.clone()));
        assert_eq!(find(None, usual.clone(), |p| p != first), Ok(gui));
        assert!(
            find(None, usual, |_| false)
                .unwrap_err()
                .contains(PROJECT_PAGE)
        );
        assert!(find(None, Vec::new(), |_| true).is_err());
    }

    #[test]
    fn the_preview_uses_localhost_and_https_only_when_trusted() {
        let s = site("shop");
        assert_eq!(
            preview_address(&s, 80, Some(443), true),
            "https://shop.localhost/"
        );
        assert_eq!(
            preview_address(&s, 80, Some(443), false),
            "http://shop.localhost/"
        );
        assert_eq!(
            preview_address(&s, 8080, None, true),
            "http://shop.localhost:8080/"
        );
        assert_eq!(
            preview_address(&s, 8080, Some(8443), true),
            "https://shop.localhost:8443/"
        );
    }

    #[test]
    fn the_start_command_quotes_both_paths() {
        assert_eq!(
            start_command(
                Path::new("C:/Program Files/Y/haskone-dev.exe"),
                Path::new("D:/my dev")
            ),
            "\"C:/Program Files/Y/haskone-dev.exe\" --root \"D:/my dev\" attach"
        );
    }
}
