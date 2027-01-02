//! `haskone-dev`: runs the local stack from a terminal (milestone M1 of
//! docs/project/phase-1-plan.md). The app's dev-environment screens drive the
//! same `haskone-core` code later.
//!
//! `start` supervises in the foreground until Ctrl+C or `stop` from another
//! terminal. The two talk through files in `<root>/run/`: the supervisor's
//! process id, a stop request and the current status. The AI servers are a
//! part of their own (`start ai`, `stop ai`; `haskone_core::part`), with
//! their files in `run/ai/`.

use haskone_core::CLI;
use haskone_core::editors::STUDIO;
use haskone_core::stack::CONFIG_FILE;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

mod ai;
mod apps;
mod diagnose;
mod gui;
mod live;
mod open;
mod pdf;
mod settings;
mod sites;
mod studio;
mod tools;
mod versions;

use haskone_core::location;
use haskone_core::part::Part;
use haskone_core::stack::{self, Stack};
use haskone_core::supervisor::{Event, Policy, Status, Supervisor};
use haskone_platform::Platform;
use serde::{Deserialize, Serialize};

/// The help text, `{product}`, `{cli}` and `{config}` standing for the
/// brand's name, its command line and its settings file (see `usage`).
const USAGE: &str = "\
Usage: {cli} [--root <folder>] <command>

Commands:
  init           Create the stack folder and a commented {config}
  setup          init, then install the newest Apache, PHP, MariaDB, phpMyAdmin
                 and Composer that are missing; run again, it installs only
                 what is still missing
  start          Start Apache, PHP and the database; stays in the foreground
                 until Ctrl+C or `{cli} stop`
  start ai       Start {product} AI (the AI router and the local models) by
                 itself; the web server need not run
  stop [ai]      Stop a running stack, or {product} AI
  status         Show each server's state
  diagnose [--json] [--fix <n> [--yes] [--expect <text>]]
                 Find why a server cannot start: busy ports and who holds
                 them, a locked data folder, a server that keeps stopping,
                 certificate trust. --fix takes action n after you confirm;
                 --expect refuses when action n no longer says <text>
  logs [name]    Show the end of a server's log (apache, php-1, database, ...)
  sites          List the sites in www/ and their addresses
  new <name>     Make a new project: a folder in www/ with a starter index.php
  ai-link        Put the local models (llama.cpp) behind the
                 AI router, so its one address serves them too (start does
                 this as well)
  hosts          Point each site's local domain name (.test unless `domain`
                 says otherwise) at this PC in the hosts file
                 (asks for administrator approval)
  trust          Trust the local certificate authority for HTTPS (your user
                 only; Windows asks you to confirm)
  untrust        Remove that trust again
  versions [service]
                 The catalog's versions, and which are installed and in use
  install <service> [version]
                 Download a version into bin/ and check its SHA-256
                 (the newest unless one is named; 8.4 takes the newest 8.4.x)
  install studio [--open <site>]
                 Download {product} Studio, and open a site in it
  use <service> <version> [--site <name>]
                 Run that version, or that PHP for one site (`use php
                 default --site <name>` gives the site the stack's PHP again)
  remove <service> <version>
                 Delete a version from bin/ that is not in use
  import-laragon <folder> [--data copy|use|skip] [--force]
                 Set this stack up from a Laragon folder: its servers, sites,
                 settings and Procfile workers. Databases are copied unless
                 --data says otherwise; the Laragon folder is not changed
  import-xampp <folder> [--data copy|use|skip] [--force]
                 The same from an XAMPP folder: its Apache, PHP and MariaDB,
                 htdocs as the sites folder, and its ports
  app <site> [on [--command <c>] [--port <n>] | proxy <port> | off]
                 Serve a site as a Node app (Next.js, Nuxt, Vite, Express...):
                 `on` runs its dev or start script with the stack on a port of
                 its own and proxies <site>.localhost to it; `proxy` only
                 proxies to an app you start; `off` serves the folder again
  composer [args...]
                 Run Composer with the stack's PHP (bin\\composer.cmd does the
                 same; put bin\\ on PATH to type just `composer`)
  settings       The ports and sites folder the stack uses
  set <setting> <value>
                 Change one: http-port, https-port (0 turns HTTPS off),
                 database-port, www (the sites folder) or domain (the local
                 domain: test, internal or home.arpa); a running stack takes
                 it at its next start
  editors        The code editors found to open sites in
  open <site> [--in <editor>]
                 Open a site's folder in a code editor (the first found unless
                 one is named, such as vscode or studio)
  studio <site>  Open a site in {product} Studio (based on Gui, github.com/brijr/gui)
                 and print the start command and address to set in it once
                 (`gui <site>` does the same)
  attach [site]  Start the stack in the background unless it runs, then wait
                 until it stops; ending the wait leaves it running (the start
                 command for {product} Studio)

The stack folder is --root, else the HASKONE_DEV_ROOT environment variable,
else a {product} folder with a stack beside the program (a portable copy),
else the folder chosen in the app, else a `dev` folder in the app's data
folder made by an earlier version, else D:\\{product} (C:\\{product} without a
D: drive).";

/// The help text with the brand's name filled in.
fn usage() -> String {
    USAGE
        .replace("{product}", haskone_brand::product!())
        .replace("{cli}", haskone_core::CLI)
        .replace("{config}", stack::CONFIG_FILE)
}

pub(crate) static PLATFORM: LazyLock<Arc<dyn Platform>> =
    LazyLock::new(|| Arc::from(haskone_platform::current()));

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args
        .first()
        .is_some_and(|a| a == haskone_core::attached::PDF_COMMAND)
    {
        return pdf::run();
    }
    let mut root = None;
    if let Some(at) = args.iter().position(|a| a == "--root") {
        if at + 1 >= args.len() {
            eprintln!("--root needs a folder\n\n{}", usage());
            return ExitCode::from(2);
        }
        root = Some(PathBuf::from(args.remove(at + 1)));
        args.remove(at);
    }
    // The app's choice of folder (`haskone_core::location`), else the
    // folder a first setup would offer.
    let root = root.unwrap_or_else(|| {
        let places = location::Places::of_process(data_dir());
        location::chosen(&places).unwrap_or_else(|| location::suggest_here(&places, false))
    });
    let root = std::path::absolute(&root).unwrap_or(root);
    let result = match args.first().map(String::as_str) {
        Some("init") => init(&root),
        Some("setup") => versions::setup(&root),
        Some("start") => part(&args).and_then(|part| start(&root, part)),
        Some("stop") => part(&args).and_then(|part| stop(&root, part)),
        Some("status") => status(&root),
        Some("diagnose") => diagnose::diagnose(&root, &args[1..]),
        Some("logs") => logs(&root, args.get(1).map(String::as_str)),
        Some("sites") => load(&root).and_then(|s| sites::sites(&s)),
        Some("ai-link") => load(&root).and_then(|s| ai::link(&s)),
        Some("new") => {
            load(&root).and_then(|s| sites::new_project(&s, args.get(1).map(String::as_str)))
        }
        Some("hosts") => {
            let elevated_run = args.iter().any(|a| a == "--elevated");
            load(&root).and_then(|s| sites::update_hosts(&s, elevated_run))
        }
        Some("trust") => load(&root).and_then(|s| sites::trust(&s)),
        Some("untrust") => load(&root).and_then(|s| sites::untrust(&s)),
        Some("versions") => versions::versions(&root, args.get(1).map(String::as_str)),
        Some("install") if args.get(1).is_some_and(|id| id == STUDIO) => {
            let rest: Vec<&str> = args[2..].iter().map(String::as_str).collect();
            studio::install(&root, &rest)
        }
        Some("install") => versions::install(
            &root,
            args.get(1).map(String::as_str),
            args.get(2).map(String::as_str),
        ),
        Some("use") => versions::use_version(&root, &args[1..]),
        Some("remove") => versions::remove(
            &root,
            args.get(1).map(String::as_str),
            args.get(2).map(String::as_str),
        ),
        Some("import-laragon") => {
            versions::import_stack(&root, &args[1..], versions::Source::Laragon)
        }
        Some("import-xampp") => versions::import_stack(&root, &args[1..], versions::Source::Xampp),
        Some("app") => apps::app(&root, &args[1..]),
        Some("composer") => return tools::composer(&root, &args[1..]),
        Some("studio" | "gui") => gui::open(&root, args.get(1).map(String::as_str)),
        Some("editors") => open::list(&root),
        Some("settings") => settings::show(&root),
        Some("set") => settings::set(&root, &args[1..]),
        Some("open") => open::open(&root, &args[1..]),
        Some("attach") => gui::attach(&root, args.get(1).map(String::as_str)),
        Some("start-detached") => part(&args).and_then(|part| gui::start_detached(&root, part)),
        Some("-h" | "--help" | "help") | None => {
            println!("{}", usage());
            Ok(())
        }
        Some(other) => Err(format!("Unknown command {other:?}.\n\n{}", usage())),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// The part `start` or `stop` is asked for.
fn part(args: &[String]) -> Result<Part, String> {
    let name = args.get(1).map(String::as_str);
    Part::named(name).ok_or_else(|| {
        format!(
            "{:?} is not a part of the stack: name `ai`, or nothing for the web server.",
            name.unwrap_or_default()
        )
    })
}

/// Reads the stack's settings; the brand names its certificates and hosts block.
pub(crate) fn load(root: &Path) -> Result<Stack, String> {
    let mut stack = Stack::load(root).map_err(|p| p.message)?;
    stack.owner = haskone_brand::PRODUCT_NAME.to_owned();
    Ok(stack)
}

/// The app's data folder, where it remembers the stack folder.
fn data_dir() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    }?;
    Some(base.join(haskone_brand::IDENTIFIER))
}

pub(crate) fn init(root: &Path) -> Result<(), String> {
    for dir in ["bin/apache", "bin/php", "bin/database", "www"] {
        fs::create_dir_all(root.join(dir))
            .map_err(|e| format!("cannot create {}: {e}", root.join(dir).display()))?;
    }
    stack::adopt_earlier_config(root);
    let config = root.join(stack::CONFIG_FILE);
    if config.exists() {
        println!("{} already exists; left as it is.", config.display());
    } else {
        fs::write(&config, stack::sample_config())
            .map_err(|e| format!("cannot write {}: {e}", config.display()))?;
        println!("Created {}.", config.display());
    }
    println!(
        "Install the servers with `{CLI} install apache`, `install php` and `install mariadb`\n\
         (or unpack them into {}\\<version>, or point `home` in {CONFIG_FILE} at existing installs),\n\
         then run `{CLI} start`.",
        root.join("bin").join("<service>").display()
    );
    Ok(())
}

/// What `run/supervisor.json` records about the running supervisor.
#[derive(Serialize, Deserialize)]
struct Lock {
    pid: u32,
}

fn run_file(root: &Path, part: Part, name: &str) -> PathBuf {
    part.run_dir(root).join(name)
}

/// The process id of the part's running supervisor, if one runs for this
/// folder.
pub(crate) fn running_part(root: &Path, part: Part) -> Option<u32> {
    let text = fs::read_to_string(run_file(root, part, "supervisor.json")).ok()?;
    let lock: Lock = serde_json::from_str(&text).ok()?;
    let path = PLATFORM.process_path(lock.pid).ok()??;
    let ours = std::env::current_exe().ok()?;
    let name = |p: &Path| p.file_name().map(|n| n.to_ascii_lowercase());
    (name(&path) == name(&ours)).then_some(lock.pid)
}

/// The web server's supervisor, if it runs.
pub(crate) fn running(root: &Path) -> Option<u32> {
    running_part(root, Part::Web)
}

/// What messages call a part.
fn title(part: Part) -> String {
    match part {
        Part::Web => "The stack".to_owned(),
        Part::Ai => haskone_core::catalog::ai_router_name(),
    }
}

/// How to type a command for a part, such as `haskone-dev stop ai`.
fn typed(command: &str, part: Part) -> String {
    let argument = part.argument().map(|a| format!(" {a}")).unwrap_or_default();
    format!("{CLI} {command}{argument}")
}

/// Whether the web server was started by an earlier version, which ran the
/// AI servers with it.
fn ai_with_web(root: &Path) -> bool {
    running(root).is_some()
        && statuses(root, Part::Web)
            .iter()
            .any(|line| Part::of(&line.name) == Part::Ai)
}

fn start(root: &Path, part: Part) -> Result<(), String> {
    if let Some(pid) = running_part(root, part) {
        return Err(format!(
            "{} in {} is already running (PID {pid}).",
            title(part),
            root.display()
        ));
    }
    if part == Part::Ai && ai_with_web(root) {
        return Err(format!(
            "{} still runs with the web server, which an earlier version started: run `{CLI} stop` and `{CLI} start` once.",
            title(part)
        ));
    }
    for left in ["stop.request", "supervisor.json"] {
        let _ = fs::remove_file(run_file(root, part, left));
    }
    let stack = load(root)?;
    println!("Preparing {} in {}", title(part), root.display());
    let programs = match stack.prepare(PLATFORM.as_ref(), part) {
        Ok(programs) => programs,
        Err(problems) => {
            diagnose::print_problems(&problems);
            return Err(format!(
                "Fix these and run `{}` again.",
                typed("start", part)
            ));
        }
    };
    if programs.is_empty() {
        return Err(match part {
            Part::Web => format!("Every server is disabled in {CONFIG_FILE}."),
            Part::Ai => format!(
                "{} is not installed (run `{CLI} install {}`), or it is off in {CONFIG_FILE}.",
                title(part),
                haskone_core::freellmapi::ID
            ),
        });
    }
    let lock = serde_json::to_string(&Lock {
        pid: std::process::id(),
    })
    .unwrap_or_default();
    fs::write(run_file(root, part, "supervisor.json"), lock)
        .map_err(|e| format!("cannot write the run state: {e}"))?;

    let interrupted = Arc::new(AtomicBool::new(false));
    {
        let interrupted = interrupted.clone();
        if let Err(e) =
            PLATFORM.on_interrupt(Box::new(move || interrupted.store(true, Ordering::SeqCst)))
        {
            println!("Note: {e}; use `{}` to stop.", typed("stop", part));
        }
    }
    let mut failures = Failures::new(&programs);
    let (tx, rx) = mpsc::channel();
    let supervise = || {
        Supervisor::start(
            programs.clone(),
            Policy::default(),
            PLATFORM.clone(),
            tx.clone(),
        )
    };
    // A pause (`haskone_core::ai_pause`) stops the AI servers and keeps
    // their supervisor's process, which starts them again.
    let data = stack.path("data");
    let paused = || part == Part::Ai && haskone_core::ai_pause::read(&data).is_some();
    let mut supervisor = if paused() {
        println!("{} is paused.", title(part));
        None
    } else {
        Some(supervise())
    };
    let mut ready = 0usize;
    let mut announced = false;
    let mut all_failed = false;
    let mut last_status = Instant::now();
    let mut live =
        (part == Part::Web).then(|| live::Live::new(root, &stack.path("etc").join("landing")));
    let mut ai = (part == Part::Ai).then(|| ai::Servers::new(root, &stack));
    // A project folder added or removed while the stack runs: the landing
    // page is written again, and an open one reloads (`projects` in its
    // status). The web server already serves a new folder by its name.
    let mut projects = stack.project_names();
    write_status(root, part, supervisor.as_ref());
    loop {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(event) => {
                if let Event::Ready { name } = &event {
                    ready += 1;
                    if let Some(ai) = &mut ai {
                        ai.ready(name);
                    }
                }
                print_event(&event);
                failures.see(&event, &stack);
                write_status(root, part, supervisor.as_ref());
                if !announced && ready >= programs.len() {
                    announced = true;
                    announce(&stack, part);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if last_status.elapsed() > Duration::from_secs(2) {
            last_status = Instant::now();
            write_status(root, part, supervisor.as_ref());
            if let Some(live) = &mut live {
                let now = stack.project_names();
                if now != projects {
                    projects = now;
                    stack.refresh_landing();
                }
                let statuses = supervisor
                    .as_ref()
                    .map(Supervisor::statuses)
                    .unwrap_or_default();
                live.write(&statuses, &projects);
            }
            if let Some(ai) = &mut ai {
                ai.look();
            }
        }
        if interrupted.load(Ordering::SeqCst) || run_file(root, part, "stop.request").exists() {
            break;
        }
        if supervisor.is_some() == paused() {
            if let Some(running) = supervisor.take() {
                println!("Pausing {}.", title(part));
                running.stop();
            } else {
                println!("Resuming {}.", title(part));
                if let Some(ai) = &mut ai {
                    ai.again();
                }
                supervisor = Some(supervise());
            }
            write_status(root, part, supervisor.as_ref());
        }
        // Paused is not over.
        if supervisor.as_ref().is_some_and(Supervisor::finished) {
            all_failed = true;
            break;
        }
    }
    println!("Stopping...");
    // The sharing gateway first: its router is about to go.
    drop(ai);
    if let Some(supervisor) = supervisor {
        supervisor.stop();
    }
    for event in rx.try_iter() {
        print_event(&event);
        failures.see(&event, &stack);
    }
    for file in ["stop.request", "supervisor.json", "status.json"] {
        let _ = fs::remove_file(run_file(root, part, file));
    }
    if !all_failed {
        let _ = fs::remove_file(run_file(root, part, "start.pid"));
    }
    if let Some(live) = live {
        live.clear();
    }
    println!("Stopped.");
    if all_failed {
        return Err(format!(
            "Every server stopped or failed; the logs are in {}.",
            stack.logs().display()
        ));
    }
    Ok(())
}

/// Turns a server the supervisor gave up on into a finding: its program,
/// last exit code and logs, read once the supervisor owns the programs.
struct Failures {
    exes: Vec<(String, PathBuf)>,
    codes: Vec<(String, Option<i32>)>,
}

impl Failures {
    fn new(programs: &[haskone_core::supervisor::Program]) -> Self {
        Self {
            exes: programs
                .iter()
                .filter(|p| p.shell.is_none())
                .map(|p| (p.name.clone(), p.exe.clone()))
                .collect(),
            codes: Vec::new(),
        }
    }

    fn see(&mut self, event: &Event, stack: &Stack) {
        match event {
            Event::Exited { name, code, .. } => {
                self.codes.retain(|(n, _)| n != name);
                self.codes.push((name.clone(), *code));
            }
            Event::GaveUp { name, .. } => {
                let exe = self
                    .exes
                    .iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, e)| e.as_path());
                let code = self
                    .codes
                    .iter()
                    .find(|(n, _)| n == name)
                    .and_then(|(_, c)| *c);
                let finding =
                    haskone_core::diagnosis::exited(name, exe, code, &stack.error_logs(name));
                diagnose::print(&finding, 1);
            }
            _ => {}
        }
    }
}

fn announce(stack: &Stack, part: Part) {
    if part == Part::Ai {
        if let Some(port) = stack.freellmapi_port() {
            println!("Ready: {} answers at http://127.0.0.1:{port}/", title(part));
        }
        println!("Press Ctrl+C to stop.");
        return;
    }
    let config = &stack.config;
    let web = if config.apache.enabled {
        Some(config.apache.port)
    } else if config.nginx.enabled {
        Some(config.nginx.port)
    } else {
        None
    };
    if let Some(port) = web {
        let address = if port == 80 {
            "http://localhost/".to_owned()
        } else {
            format!("http://localhost:{port}/")
        };
        println!("Ready: {address} serves {}", stack.www().display());
        sites::describe(stack);
    }
    if config.database.enabled {
        println!(
            "Database: 127.0.0.1:{}, user root, no password",
            config.database.port
        );
    }
    println!("Press Ctrl+C to stop.");
}

fn print_event(event: &Event) {
    let time = haskone_core::now_utc();
    let line = match event {
        Event::Started { name, pid } => format!("{name} started (PID {pid})"),
        Event::Ready { name } => format!("{name} is ready"),
        Event::Exited {
            name,
            code,
            restart_in,
        } => {
            let code = code.map_or(
                "no exit code".to_owned(),
                haskone_core::supervisor::exit_code,
            );
            match restart_in {
                Some(wait) => format!(
                    "{name} stopped unexpectedly ({code}); restarting in {} s",
                    wait.as_secs_f32()
                ),
                None => format!("{name} stopped unexpectedly ({code})"),
            }
        }
        Event::GaveUp { name, reason } => format!("{name} failed: {reason}"),
        Event::Stopped { name } => format!("{name} stopped"),
    };
    println!("[{time}] {line}");
}

/// Each server's state, for the app and the other commands; none while the
/// AI servers are paused.
fn write_status(root: &Path, part: Part, supervisor: Option<&Supervisor>) {
    let statuses: Vec<Status> = supervisor.map(Supervisor::statuses).unwrap_or_default();
    if let Ok(text) = serde_json::to_string_pretty(&statuses) {
        let path = run_file(root, part, "status.json");
        let temporary = path.with_extension("json.tmp");
        if fs::write(&temporary, text).is_ok() {
            let _ = fs::rename(temporary, path);
        }
    }
}

fn stop(root: &Path, part: Part) -> Result<(), String> {
    let Some(pid) = running_part(root, part) else {
        println!("{} in {} is not running.", title(part), root.display());
        return Ok(());
    };
    fs::write(run_file(root, part, "stop.request"), "")
        .map_err(|e| format!("cannot write the stop request: {e}"))?;
    print!("Stopping (PID {pid})");
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        if running_part(root, part).is_none() {
            println!("\nStopped.");
            return Ok(());
        }
        print!(".");
        let _ = std::io::Write::flush(&mut std::io::stdout());
        std::thread::sleep(Duration::from_millis(500));
    }
    Err(format!("\n{} did not stop within a minute.", title(part)))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StatusLine {
    name: String,
    state: String,
    reason: Option<String>,
    pid: Option<u32>,
    port: Option<u16>,
    restarts: u32,
    #[serde(default)]
    last_exit: Option<i32>,
}

/// The servers of a part as its supervisor last wrote them.
fn statuses(root: &Path, part: Part) -> Vec<StatusLine> {
    fs::read_to_string(run_file(root, part, "status.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// How far a running stack has come: whether every server is running, and
/// the names of those that failed. None until the first status is written.
pub(crate) fn readiness(root: &Path) -> Option<(bool, Vec<String>)> {
    let lines = statuses(root, Part::Web);
    if lines.is_empty() {
        return None;
    }
    let failed = lines
        .iter()
        .filter(|l| l.state == "failed")
        .map(|l| l.name.clone())
        .collect();
    let all = lines.iter().all(|l| l.state == "running");
    Some((all, failed))
}

/// The servers of a running part that failed, with their last exit code.
pub(crate) fn failed(root: &Path, part: Part) -> Vec<(String, Option<i32>)> {
    statuses(root, part)
        .into_iter()
        .filter(|l| l.state == "failed")
        .map(|l| (l.name, l.last_exit))
        .collect()
}

fn status(root: &Path) -> Result<(), String> {
    for part in Part::ALL {
        let Some(pid) = running_part(root, part) else {
            println!("{} in {} is not running.", title(part), root.display());
            continue;
        };
        println!(
            "{} is running (supervisor PID {pid}) in {}",
            title(part),
            root.display()
        );
        if part == Part::Ai && haskone_core::ai_pause::read(&root.join("data")).is_some() {
            println!("  paused");
        }
        for line in statuses(root, part) {
            let pid = line.pid.map_or(String::new(), |p| format!("PID {p}"));
            let port = line.port.map_or(String::new(), |p| format!("port {p}"));
            let restarts = if line.restarts > 0 {
                format!("{} restarts", line.restarts)
            } else {
                String::new()
            };
            println!(
                "  {:<22} {:<11} {:<10} {:<10} {restarts}",
                line.name, line.state, pid, port
            );
            if let Some(reason) = line.reason {
                println!("                         {reason}");
            }
        }
    }
    Ok(())
}

fn logs(root: &Path, name: Option<&str>) -> Result<(), String> {
    let dir = root.join("logs");
    let Some(name) = name else {
        let mut names: Vec<String> = fs::read_dir(&dir)
            .map_err(|_| format!("No logs yet in {}.", dir.display()))?
            .filter_map(Result::ok)
            .filter_map(|e| {
                e.file_name()
                    .to_str()?
                    .strip_suffix(".log")
                    .map(str::to_owned)
            })
            .collect();
        names.sort();
        println!("Logs in {}:\n  {}", dir.display(), names.join("\n  "));
        return Ok(());
    };
    if name.contains(['/', '\\']) || name.contains("..") {
        return Err("A log name is a plain name such as apache or php-1.".into());
    }
    let path = dir.join(format!("{name}.log"));
    let text = fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let text = String::from_utf8_lossy(&text);
    let lines: Vec<&str> = text.lines().collect();
    for line in &lines[lines.len().saturating_sub(40)..] {
        println!("{line}");
    }
    Ok(())
}
