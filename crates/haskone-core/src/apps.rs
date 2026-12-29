//! Node apps: sites the stack runs as a program and serves through the web
//! server as a reverse proxy, such as Next.js, Nuxt, Vite or Express.
//!
//! A site is one when `[sites.<name>]` in `haskone.toml` gives a `port`:
//! with a `command`, the stack runs it in the site's folder with `PORT` set
//! and proxies `<name>.localhost` to that port; without one, it only proxies
//! to an app started some other way. Nothing runs by itself: a folder that
//! looks like a Node app is only offered (see [`detect`]).

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// Where ports for apps are looked for first.
pub const FIRST_PORT: u16 = 3100;

/// The placeholder in a command that becomes the app's port.
pub const PORT: &str = "{port}";

/// What [`detect`] found in a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detected {
    /// The command to run it with, `{port}` where its port goes.
    pub command: String,
    /// Its framework as a logo name (`nextdotjs`, `nuxt`, `vite`, `astro`),
    /// else `nodedotjs`.
    pub framework: &'static str,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Package {
    scripts: std::collections::BTreeMap<String, String>,
    dependencies: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(rename = "devDependencies")]
    dev_dependencies: std::collections::BTreeMap<String, serde_json::Value>,
}

fn package(folder: &Path) -> Option<Package> {
    let text = fs::read_to_string(folder.join("package.json")).ok()?;
    serde_json::from_str(&text).ok()
}

/// Files that make a folder a PHP site, whose `package.json` only builds
/// its assets (Laravel's Vite, WordPress themes).
const PHP_SIGNS: [&str; 5] = [
    "index.php",
    "public/index.php",
    "artisan",
    "composer.json",
    "wp-load.php",
];

/// The framework a `package.json` depends on, as a logo name.
fn framework_of(package: &Package) -> &'static str {
    let has = |name: &str| {
        package.dependencies.contains_key(name) || package.dev_dependencies.contains_key(name)
    };
    if has("next") {
        "nextdotjs"
    } else if has("nuxt") {
        "nuxt"
    } else if has("astro") {
        "astro"
    } else if has("vite") {
        "vite"
    } else {
        "nodedotjs"
    }
}

/// The framework of a Node project folder, for its logo, from its
/// `package.json`; none when there is no readable one.
pub fn framework(folder: &Path) -> Option<&'static str> {
    package(folder).map(|p| framework_of(&p))
}

/// Whether `folder` looks like a Node app: a `package.json` with a `dev` or
/// `start` script, and none of the files of a PHP site. Gives the command
/// that would run it on a given port.
pub fn detect(folder: &Path) -> Option<Detected> {
    if PHP_SIGNS.iter().any(|f| folder.join(f).exists()) {
        return None;
    }
    let package = package(folder)?;
    let (name, script) = ["dev", "start"]
        .iter()
        .find_map(|name| package.scripts.get(*name).map(|s| (*name, s.as_str())))?;
    let run = if name == "start" {
        "npm start".to_owned()
    } else {
        format!("npm run {name}")
    };
    Some(Detected {
        command: format!("{run}{}", port_flags(script)),
        framework: framework_of(&package),
    })
}

/// What a dev server that ignores `PORT` needs to listen where the proxy
/// sends requests: Vite and Astro default to `localhost`, which may be
/// only `::1`, and pick another port when theirs is busy.
fn port_flags(script: &str) -> String {
    let words: Vec<&str> = script.split_whitespace().collect();
    let runs = |tool: &str| {
        words
            .iter()
            .any(|w| *w == tool || w.ends_with(&format!("/{tool}")))
    };
    if runs("vite") && !words.contains(&"build") {
        format!(" -- --port {PORT} --strictPort --host 127.0.0.1")
    } else if runs("astro") || (runs("ng") && words.contains(&"serve")) {
        format!(" -- --port {PORT} --host 127.0.0.1")
    } else {
        String::new()
    }
}

/// A command with its port filled in.
pub fn command_line(command: &str, port: u16) -> String {
    command.replace(PORT, &port.to_string())
}

/// The first port from [`FIRST_PORT`] that is not `taken` and that `free`
/// accepts (nothing listens on it).
pub fn free_port(taken: &[u16], free: impl Fn(u16) -> bool) -> Option<u16> {
    (FIRST_PORT..u16::MAX).find(|port| !taken.contains(port) && free(*port))
}

/// The newest Node.js install in `bin/node/`, by its folder.
pub fn node_home(bin: &Path) -> Option<PathBuf> {
    crate::tools::newest(bin, "node", "node.exe")
}

/// A site served as an app, from `[sites.<name>]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App {
    pub site: String,
    pub port: u16,
    /// What runs it; none: the proxy only, to an app started elsewhere.
    pub command: Option<String>,
}

impl App {
    /// The supervisor's name for its program.
    pub fn program_name(&self) -> String {
        format!("app-{}", self.site)
    }
}

/// The program that runs an app in its site's folder: its command through
/// the shell, with `PORT` set, the stack's Node.js (when installed) first
/// on `PATH`, and `BROWSER=none` so that no dev server opens a browser.
pub fn program(
    app: &App,
    command: &str,
    folder: &Path,
    node: Option<&Path>,
    database_port: Option<u16>,
    logs: &Path,
) -> crate::supervisor::Program {
    let mut env = vec![
        ("PORT".to_owned(), app.port.to_string()),
        ("BROWSER".to_owned(), "none".to_owned()),
    ];
    if let Some(node) = node {
        let mut path = vec![node.to_path_buf()];
        path.extend(
            std::env::var_os("PATH").map_or_else(Vec::new, |p| std::env::split_paths(&p).collect()),
        );
        if let Ok(joined) = std::env::join_paths(path) {
            env.push(("PATH".to_owned(), joined.to_string_lossy().into_owned()));
        }
    }
    if let Some(port) = database_port {
        for name in crate::templates::DATABASE_PORT_NAMES {
            env.push((name.to_owned(), port.to_string()));
        }
    }
    let line = command_line(command, app.port);
    crate::supervisor::Program {
        name: app.program_name(),
        exe: PathBuf::from(&line),
        args: Vec::new(),
        env,
        cwd: Some(folder.to_path_buf()),
        log: logs.join(format!("{}.log", app.program_name())),
        // Dev servers may listen on ::1 only, and compile for a while
        // before they do; the proxy answers 502 until then.
        ready_port: None,
        stop: None,
        shell: Some(line),
    }
}

/// Whether `node.exe` is on `PATH`.
pub fn node_on_path() -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join("node.exe").is_file()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("haskone-apps-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for (file, text) in files {
            fs::write(dir.join(file), text).unwrap();
        }
        dir
    }

    #[test]
    fn runs_the_dev_script_with_the_flags_its_server_needs() {
        let next = folder(
            "next",
            &[(
                "package.json",
                r#"{"scripts":{"dev":"next dev","start":"next start"},"dependencies":{"next":"16"}}"#,
            )],
        );
        assert_eq!(
            detect(&next),
            Some(Detected {
                command: "npm run dev".into(),
                framework: "nextdotjs"
            })
        );
        let vite = folder(
            "vite",
            &[
                (
                    "package.json",
                    r#"{"scripts":{"dev":"vite"},"devDependencies":{"vite":"8"}}"#,
                ),
                ("index.html", "<!doctype html>"),
            ],
        );
        let found = detect(&vite).unwrap();
        assert_eq!(found.framework, "vite");
        assert_eq!(
            command_line(&found.command, 3101),
            "npm run dev -- --port 3101 --strictPort --host 127.0.0.1"
        );
        let express = folder(
            "express",
            &[("package.json", r#"{"scripts":{"start":"node server.js"}}"#)],
        );
        assert_eq!(detect(&express).unwrap().command, "npm start");
        for dir in [next, vite, express] {
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn a_php_site_with_asset_scripts_is_not_an_app() {
        let laravel = folder(
            "laravel",
            &[
                ("package.json", r#"{"scripts":{"dev":"vite"}}"#),
                ("artisan", ""),
            ],
        );
        assert_eq!(detect(&laravel), None);
        let no_script = folder(
            "lib",
            &[("package.json", r#"{"scripts":{"test":"node t.js"}}"#)],
        );
        assert_eq!(detect(&no_script), None);
        let bad = folder("bad", &[("package.json", "{")]);
        assert_eq!(detect(&bad), None);
        for dir in [laravel, no_script, bad] {
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn picks_a_port_nobody_uses() {
        assert_eq!(free_port(&[3100, 3101], |p| p != 3102), Some(3103));
        assert_eq!(command_line("npm run dev", 3100), "npm run dev");
    }
}
