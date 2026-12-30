//! `studio <site>` (or `gui <site>`) opens a site in haskone Studio, giving
//! it the site's address and starting the stack in the background when it is
//! not running. An installed Gui in its place (see `haskone_core::gui`)
//! takes no address: `attach [site]` is the start command to set there. It
//! starts the stack the same way, then stays until the stack stops.
//!
//! Gui ends a start command with `taskkill /T /F` whenever a preview
//! closes, which takes every process descended from the command with it.
//! The stack is therefore started by a helper (`start-detached`) that exits
//! at once, so that it has no living parent in Gui's tree, and with its
//! output in logs/start.log. Closing Gui only ends the wait.

use haskone_core::CLI;
use std::fs::{self, File};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use haskone_core::editors::STUDIO_NAME;
use haskone_core::gui;
use haskone_core::part::Part;
use haskone_core::sites::Site;
use haskone_core::stack::Stack;

use crate::sites::ports;
use crate::{PLATFORM, load, readiness, running};

fn this_exe() -> Result<std::path::PathBuf, String> {
    std::env::current_exe().map_err(|e| format!("cannot find this program: {e}"))
}

/// The site, and the `.localhost` address Gui previews it at.
fn preview(stack: &Stack, name: &str) -> Result<(Site, String), String> {
    let (sites, _) = stack.sites();
    let site = sites
        .into_iter()
        .find(|s| s.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| format!("There is no site {name} in {}.", stack.www().display()))?;
    let (http, https) = ports(stack).ok_or(concat!(
        "Apache and Nginx are both off in ",
        haskone_brand::config_file!(),
        "."
    ))?;
    let trusted = https.is_some()
        && stack
            .authority()
            .ok()
            .is_some_and(|a| PLATFORM.is_ca_trusted(a.der()).unwrap_or(false));
    let address = gui::preview_address(&site, http, https, trusted);
    Ok((site, address))
}

pub fn open(root: &Path, name: Option<&str>) -> Result<(), String> {
    let name = name.ok_or(concat!(
        "Name the site: ",
        haskone_brand::cli!(),
        " studio <site>"
    ))?;
    let stack = load(root)?;
    let (site, address) = preview(&stack, name)?;
    let exe = stack.studio_exe()?;
    let studio = gui::is_studio(&exe);
    Command::new(&exe)
        .args(studio.then(|| gui::site_argument(&address)))
        .args(
            stack
                .freellmapi_port()
                .filter(|_| studio)
                .map(gui::router_argument),
        )
        .arg(&site.folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot start {}: {e}", exe.display()))?;
    println!("Opened {} in {STUDIO_NAME}.", site.folder.display());
    if studio {
        println!("It shows {address} as soon as the site answers.");
        if running(root).is_none() {
            // The Studio is open already and waits for the site.
            let pid = start_in_background(root)?;
            let deadline = Instant::now() + EARLY_EXIT;
            while running(root).is_none() && Instant::now() < deadline {
                still_starting(root, pid)?;
                std::thread::sleep(Duration::from_millis(250));
            }
        }
        return Ok(());
    }
    let command = gui::start_command(&this_exe()?, root);
    if gui::has_node_project(&site.folder) {
        println!(
            "{STUDIO_NAME} offers the site's own package.json dev script. For its PHP pages, set \
             this instead:"
        );
    } else {
        println!(
            "{STUDIO_NAME} does not find a dev server for a PHP site. Set this once for the project:"
        );
    }
    println!("  Start command: {command} {}", site.name);
    println!("  Address:       {address}");
    println!(
        "The command starts the stack when it is not running. Closing the preview leaves the stack \
         running; `{CLI} stop` stops it."
    );
    Ok(())
}

fn pid_file(root: &Path, part: Part) -> std::path::PathBuf {
    part.run_dir(root).join("start.pid")
}

/// The hidden helper: starts the part's `start` detached, writes its PID to
/// start.pid in its run folder and exits. Not printed: a detached program inherits the
/// helper's standard handles, and one holding a pipe or Gui's terminal
/// would keep it open for as long as the stack runs.
pub fn start_detached(root: &Path, part: Part) -> Result<(), String> {
    let logs = root.join("logs");
    fs::create_dir_all(&logs).map_err(|e| format!("cannot create {}: {e}", logs.display()))?;
    let path = logs.join(part.start_log());
    let log = File::create(&path).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let err = log
        .try_clone()
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let mut command = Command::new(this_exe()?);
    command
        .arg("--root")
        .arg(root)
        .arg("start")
        .args(part.argument())
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(err);
    let child = PLATFORM
        .spawn_detached(command)
        .map_err(|e| format!("cannot start the stack: {e}"))?;
    let pid = pid_file(root, part);
    fs::create_dir_all(part.run_dir(root))
        .and_then(|()| fs::write(&pid, child.id().to_string()))
        .map_err(|e| format!("cannot write {}: {e}", pid.display()))
}

fn log_tail(root: &Path) -> String {
    let text = fs::read_to_string(root.join("logs").join("start.log")).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(15)..].join("\n")
}

/// How long `studio` watches the stack it started, to say why when it ends
/// at once (a port in use, say).
const EARLY_EXIT: Duration = Duration::from_secs(5);

/// Starts the stack through the helper; its PID.
fn start_in_background(root: &Path) -> Result<u32, String> {
    println!(
        "Starting the stack in {} in the background (its output: logs/start.log).",
        root.display()
    );
    let _ = fs::remove_file(pid_file(root, Part::Web));
    // The last run's status would read as ready.
    let _ = fs::remove_file(root.join("run").join("status.json"));
    let status = Command::new(this_exe()?)
        .arg("--root")
        .arg(root)
        .arg("start-detached")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("cannot start the stack: {e}"))?;
    fs::read_to_string(pid_file(root, Part::Web))
        .ok()
        .filter(|_| status.success())
        .and_then(|text| text.trim().parse().ok())
        .ok_or_else(|| "The stack could not be started in the background.".into())
}

fn still_starting(root: &Path, pid: u32) -> Result<(), String> {
    if PLATFORM.process_path(pid).ok().flatten().is_some() {
        Ok(())
    } else {
        Err(format!("The stack did not start:\n{}", log_tail(root)))
    }
}

pub fn attach(root: &Path, name: Option<&str>) -> Result<(), String> {
    let stack = load(root)?;
    let address = name
        .map(|n| preview(&stack, n).map(|(_, address)| address))
        .transpose()?;
    if running(root).is_none() {
        let pid = start_in_background(root)?;
        let deadline = Instant::now() + Duration::from_secs(120);
        while running(root).is_none() {
            still_starting(root, pid)?;
            if Instant::now() > deadline {
                return Err(format!("The stack did not start:\n{}", log_tail(root)));
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }
    // Gui previews the address once it answers, so it is printed only when
    // every server is ready.
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        match readiness(root) {
            Some((true, _)) => break,
            Some((false, failed)) if !failed.is_empty() => {
                eprintln!(
                    "Not started: {}. See `{CLI} logs <name>`.",
                    failed.join(", ")
                );
                break;
            }
            _ if Instant::now() > deadline || running(root).is_none() => break,
            _ => std::thread::sleep(Duration::from_millis(250)),
        }
    }
    let Some(pid) = running(root) else {
        return Err(format!(
            "The stack stopped while starting:\n{}",
            log_tail(root)
        ));
    };
    println!("The stack in {} is running (PID {pid}).", root.display());
    if let Some(address) = address {
        // Gui also finds the preview from an address printed here.
        println!("Ready: {address}");
    }
    println!("Ending this command leaves the stack running; `{CLI} stop` stops it.");
    while running(root).is_some() {
        std::thread::sleep(Duration::from_secs(1));
    }
    println!("The stack stopped.");
    Ok(())
}
