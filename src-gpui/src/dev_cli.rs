//! Where the local stack lives and how the app runs its command line,
//! `haskone-dev.exe`: the stack folder, the program beside the app, a run
//! to its end or one that outlives the call, and Start and Stop. Kept apart
//! from `commands` (the Localhost page's requests) so the tray menu in
//! `shell` can start and stop the stack too without the two modules using
//! each other.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use haskone_core::location;
use haskone_core::part::Part;
use haskone_core::run_state;
use haskone_core::stack::{Stack, has_config};

use crate::native_runtime::Host;

/// The command line's file name beside the app (`<stem>-dev.exe`, as the
/// installer names it).
pub(crate) const CLI: &str = concat!(haskone_brand::cli!(), ".exe");
/// The name cargo builds it under, whatever the brand.
const BUILT_CLI: &str = "haskone-dev.exe";

/// Whether this copy is portable, as the host last learned it (the updater
/// knows; the tray, which may ask first, does without).
static PORTABLE: AtomicBool = AtomicBool::new(false);

pub(crate) fn set_portable(portable: bool) {
    PORTABLE.store(portable, Ordering::Relaxed);
}

/// What decides the stack folder: the app's data folder (its own for a
/// test instance, which has its own identifier) and the program's folder.
pub(crate) fn places(host: &Host) -> location::Places {
    location::Places::of_process(host.path().app_local_data_dir().ok())
}

/// The stack folder (`haskone_core::location`): the one set or found, else
/// the one a first setup offers.
pub fn root(host: &Host) -> Result<PathBuf, String> {
    let places = places(host);
    Ok(location::chosen(&places)
        .unwrap_or_else(|| location::suggest_here(&places, PORTABLE.load(Ordering::Relaxed))))
}

/// The command line: `HASKONE_DEV_CLI` when set, else beside the app; a
/// development build, which runs from a copy in its own folder, falls back
/// to the one cargo builds into the workspace's `target/debug`.
pub(crate) fn cli() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("HASKONE_DEV_CLI") {
        return Some(PathBuf::from(path)).filter(|p| p.is_file());
    }
    let exe = std::env::current_exe().ok()?;
    let beside = exe.with_file_name(CLI);
    if beside.is_file() || !cfg!(debug_assertions) {
        return Some(beside).filter(|p| p.is_file());
    }
    Some(dev_build_cli()).filter(|p| p.is_file())
}

/// Where cargo puts the command line in a development build of this
/// workspace: `CARGO_TARGET_DIR` when the build set it, else `target`.
fn dev_build_cli() -> PathBuf {
    // The manifest is src-gpui's; the workspace is its parent folder.
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = option_env!("CARGO_TARGET_DIR").map_or_else(
        || workspace.parent().unwrap_or(workspace).join("target"),
        PathBuf::from,
    );
    target.join("debug").join(BUILT_CLI).components().collect()
}

/// A command line run to its end, with no window, its output read.
pub(crate) fn run_cli(root: &Path, args: &[&str]) -> Result<String, String> {
    let cli = cli().ok_or_else(missing_cli)?;
    let mut command = Command::new(cli);
    command
        .arg("--root")
        .arg(root)
        .args(args)
        .stdin(Stdio::null());
    no_window(&mut command);
    let output = command.output().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    if output.status.success() {
        Ok(text)
    } else {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        Err(if error.is_empty() {
            text.trim().to_owned()
        } else {
            error
        })
    }
}

fn missing_cli() -> String {
    format!("{CLI} is not next to the app; reinstall the app, or set HASKONE_DEV_CLI.")
}

#[cfg(windows)]
fn no_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn no_window(_: &mut Command) {}

/// Starts a program that outlives this call. An elevated app starts it
/// with standard rights through the desktop shell (`argus_app::tasks`), so
/// the servers never run as administrator; otherwise with no window.
pub(crate) fn launch(root: &Path, args: &[&str]) -> Result<(), String> {
    launch_with(cli().ok_or_else(missing_cli)?, root, args)
}

/// The command line a start runs. A development build runs a copy of the
/// one cargo builds (`target/debug/served/`): the stack keeps its program
/// open while it runs, and the copy leaves cargo free to replace the
/// original meanwhile. The copy keeps the file name, by which the run state
/// knows the supervisor. The web part and the AI part run at the same time,
/// so each has its own copy, always in the same place: the firewall rule
/// for sharing names the AI part's program. The original runs only when no
/// copy can be made.
fn served_cli(cli: PathBuf, part: Part) -> PathBuf {
    if !cfg!(debug_assertions) || cli != dev_build_cli() {
        return cli;
    }
    let folder = cli.with_file_name(match part {
        Part::Ai => "served",
        Part::Web => "served-web",
    });
    let copy = folder.join(CLI);
    let made = std::fs::create_dir_all(&folder).and_then(|()| std::fs::copy(&cli, &copy));
    if made.is_ok() { copy } else { cli }
}

fn launch_with(cli: PathBuf, root: &Path, args: &[&str]) -> Result<(), String> {
    if argus_core::privilege::is_elevated() {
        let quote = argus_app::tasks::quote;
        let mut line = format!(
            "{} --root {}",
            quote(cli.to_str().ok_or_else(missing_cli)?),
            quote(&root.display().to_string())
        );
        for arg in args {
            line.push(' ');
            line.push_str(&quote(arg));
        }
        return argus_app::tasks::launch(0, line, false)
            .map_err(|e| std::io::Error::from_raw_os_error(e.code as i32).to_string());
    }
    let mut command = Command::new(cli);
    command
        .arg("--root")
        .arg(root)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    no_window(&mut command);
    command.spawn().map(drop).map_err(|e| e.to_string())
}

/// Starts a part of the stack in the background, creating the stack's
/// folder on the first start. Its progress shows in the run state; a start that fails leaves
/// its reasons in `logs/` (`Part::start_log`) and the findings.
pub fn dev_stack_start(host: &Host, part: Part) -> Result<(), String> {
    let root = root(host)?;
    if !has_config(&root) {
        run_cli(&root, &["init"])?;
    }
    let cli = served_cli(cli().ok_or_else(missing_cli)?, part);
    let args: Vec<&str> = ["start-detached"]
        .into_iter()
        .chain(part.argument())
        .collect();
    launch_with(cli, &root, &args)
}

/// Asks a running part to stop: the supervisor sees the request and
/// stops the servers in order, the database with its own shutdown.
pub fn dev_stack_stop(host: &Host, part: Part) -> Result<(), String> {
    let root = root(host)?;
    let run = part.run_dir(&root);
    std::fs::create_dir_all(&run).map_err(|e| e.to_string())?;
    std::fs::write(run.join("stop.request"), b"").map_err(|e| e.to_string())
}

/// What the stack is doing, as the tray menu shows it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunSummary {
    pub running: bool,
    /// A start is under way: its helper runs, the supervisor not yet.
    pub starting: bool,
    /// A stop was asked for and the supervisor still runs.
    pub stopping: bool,
}

/// A part's run state, read from its folder (a few file checks); none
/// without the command line or an installed AI server, as there is then
/// nothing to start or stop.
pub fn run_summary(host: &Host, part: Part) -> Option<RunSummary> {
    cli()?;
    let root = root(host).ok()?;
    if part == Part::Ai {
        let stack = Stack::load(&root).ok()?;
        stack.freellmapi_port().or(stack.llamacpp_port())?;
    }
    let platform = haskone_platform::current();
    let run = run_state::read(&root, part, platform.as_ref(), CLI);
    let running = run.running();
    Some(RunSummary {
        running,
        starting: run.starting.is_some() && !running,
        stopping: run.stopping,
    })
}

#[cfg(test)]
mod tests {
    use super::{CLI, dev_build_cli};

    #[test]
    fn a_development_build_looks_for_the_command_line_in_target_debug() {
        let path = dev_build_cli();
        assert!(path.ends_with(std::path::Path::new("debug").join(CLI)));
        assert!(!path.components().any(|c| c.as_os_str() == ".."));
    }
}
