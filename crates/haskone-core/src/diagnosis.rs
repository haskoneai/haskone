//! Diagnosis: when a server cannot start, collect the evidence and say what
//! is wrong in one plain finding, with the actions that fix it
//! (docs/project/phase-1-plan.md, section 7).
//!
//! Every check here reads only: actions are described, and the caller runs
//! one only after the user confirms it. Nothing in this module depends on the
//! stack's configuration types, so the stack can use it without a cycle.

use crate::CLI;
use crate::CONFIG_FILE;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use haskone_platform::{Holder, HttpQueue, Platform, Protocol};

/// What is wrong, the evidence for it, and what can be done about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// One sentence: "Port 80 is used by Skype (PID 4312)."
    pub summary: String,
    /// Evidence: log lines, registered addresses, the holder's path.
    pub details: Vec<String>,
    pub actions: Vec<Action>,
}

/// Something the user can do about a finding. Each states exactly what it
/// stops or changes, so the confirmation can quote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// End a process the stack did not start. `path` is its program, checked
    /// again just before ending it; without one it is not ended.
    EndProcess {
        pid: u32,
        name: String,
        path: Option<PathBuf>,
    },
    /// Stop an OS service. Needs administrator rights.
    StopService { name: String, label: String },
    /// Change a port setting in the stack's configuration.
    UsePort {
        section: String,
        key: String,
        port: u16,
    },
    /// Read a log for the full story.
    ReadLog { path: PathBuf },
    /// A change the user makes in another program; the text says how.
    Manual { text: String },
    /// Install the newest catalog version of a server that is missing.
    /// `service` is the catalog id (`apache`, `php`, `mariadb`).
    Install { service: String, name: String },
    /// Trust the stack's certificate authority for the current user;
    /// Windows asks the user to confirm.
    Trust,
}

impl Action {
    /// The confirmation text: what will be stopped or changed.
    pub fn describe(&self) -> String {
        match self {
            Self::EndProcess { pid, name, .. } => format!(
                "End {name} (PID {pid}). Anything unsaved in it is lost; it may start again with Windows or its own app."
            ),
            Self::StopService { name, label } => format!(
                "Stop the {label} service ({name}) until the next restart. This needs administrator rights: in an administrator terminal run `net stop {name}`; to keep it off, set its startup type to Manual in Services."
            ),
            Self::UsePort { section, key, port } => {
                format!("Set [{section}] {key} = {port} in {CONFIG_FILE}.")
            }
            Self::ReadLog { path } => format!("Read {}.", path.display()),
            Self::Manual { text } => text.clone(),
            Self::Install { service, name } => format!(
                "Install the newest {name} {product} knows ({CLI} install {service}).",
                product = haskone_brand::PRODUCT_NAME
            ),
            Self::Trust => "Trust the stack's certificate authority for your user. Windows asks you to confirm.".to_owned(),
        }
    }
}

/// Well-known programs that take web and database ports, by executable name.
const KNOWN_PROGRAMS: &[(&str, &str)] = &[
    ("skype.exe", "Skype"),
    ("w3wp.exe", "IIS"),
    ("inetinfo.exe", "IIS"),
    ("httpd.exe", "Apache"),
    ("nginx.exe", "Nginx"),
    ("caddy.exe", "Caddy"),
    ("mysqld.exe", "MySQL"),
    ("mysqld-nt.exe", "MySQL"),
    ("mariadbd.exe", "MariaDB"),
    ("postgres.exe", "PostgreSQL"),
    ("teamviewer_service.exe", "TeamViewer"),
    ("vmware-hostd.exe", "VMware Workstation's shared VMs"),
    ("node.exe", "Node.js"),
    ("php.exe", "PHP"),
    ("php-cgi.exe", "PHP"),
    ("java.exe", "Java"),
    ("docker-proxy.exe", "Docker"),
    ("com.docker.backend.exe", "Docker Desktop"),
    ("wslrelay.exe", "WSL"),
];

/// Well-known services, by key name (case ignored).
const KNOWN_SERVICES: &[(&str, &str)] = &[
    ("w3svc", "IIS"),
    ("was", "IIS process activation"),
    ("iisadmin", "IIS Admin"),
    ("msdepsvc", "Web Deploy"),
    ("wmsvc", "IIS Web Management"),
    ("reportserver", "SQL Server Reporting Services"),
    (
        "sqlserverreportingservices",
        "SQL Server Reporting Services",
    ),
    ("peerdistsvc", "BranchCache"),
    ("mysql", "MySQL"),
    ("mysql80", "MySQL 8.0"),
    ("mysql84", "MySQL 8.4"),
    ("mysql57", "MySQL 5.7"),
    ("mariadb", "MariaDB"),
    ("apache2.4", "Apache"),
    ("apache2.2", "Apache"),
    ("wampapache64", "WampServer's Apache"),
    ("wampmysqld64", "WampServer's MySQL"),
    ("wampmariadb64", "WampServer's MariaDB"),
];

/// Other local web stacks, recognised by a folder in the program's path.
const KNOWN_STACKS: &[(&str, &str)] = &[
    ("xampp", "XAMPP"),
    ("laragon", "Laragon"),
    ("wamp", "WampServer"),
    ("mamp", "MAMP"),
    ("ampps", "AMPPS"),
    ("uwamp", "UwAmp"),
    ("usbwebserver", "USBWebserver"),
];

/// The System process: HTTP.sys answers under it.
const SYSTEM_PID: u32 = 4;

/// A person's name for a holder: "Apache from XAMPP (httpd.exe, PID 812)".
pub fn describe_holder(holder: &Holder) -> String {
    if let Some(service) = &holder.service {
        let label = service_label(service);
        return if label == *service {
            format!("the {service} service (PID {})", holder.pid)
        } else {
            format!("{label} (the {service} service, PID {})", holder.pid)
        };
    }
    if holder.pid == SYSTEM_PID {
        return "Windows' web server HTTP.sys (System, PID 4)".to_owned();
    }
    if holder.name.is_empty() {
        return format!("process {}", holder.pid);
    }
    let lower = holder.name.to_ascii_lowercase();
    let program = KNOWN_PROGRAMS
        .iter()
        .find(|(exe, _)| *exe == lower)
        .map(|(_, label)| *label);
    let stack = holder.path.as_deref().and_then(stack_of);
    match (program, stack) {
        (Some(program), Some(stack)) => {
            format!(
                "{program} from {stack} ({}, PID {})",
                holder.name, holder.pid
            )
        }
        (Some(program), None) => format!("{program} ({}, PID {})", holder.name, holder.pid),
        (None, Some(stack)) => format!("{} from {stack} (PID {})", holder.name, holder.pid),
        (None, None) => format!("{} (PID {})", holder.name, holder.pid),
    }
}

fn service_label(service: &str) -> String {
    let lower = service.to_ascii_lowercase();
    KNOWN_SERVICES
        .iter()
        .find(|(name, _)| *name == lower)
        .map_or_else(|| service.to_owned(), |(_, label)| (*label).to_owned())
}

/// The local web stack a program belongs to, from its path.
fn stack_of(path: &Path) -> Option<&'static str> {
    let lower = path.to_string_lossy().to_ascii_lowercase();
    let parts: Vec<&str> = lower.split(['\\', '/']).collect();
    KNOWN_STACKS
        .iter()
        .find(|(folder, _)| parts.iter().any(|part| part.starts_with(folder)))
        .map(|(_, label)| *label)
}

/// A setting label as the stack names it, `[apache] port`, split in two.
fn split_setting(setting: &str) -> Option<(String, String)> {
    let rest = setting.strip_prefix('[')?;
    let (section, key) = rest.split_once(']')?;
    Some((section.trim().to_owned(), key.trim().to_owned()))
}

/// Ports to offer instead of a busy one, most familiar first.
fn alternatives(port: u16) -> Vec<u16> {
    let start: Vec<u16> = match port {
        80 => vec![8080, 8000, 8081, 8888],
        443 => vec![8443, 4443, 9443],
        3306 => vec![3307, 3308, 3310],
        5432 => vec![5433, 5434],
        _ => Vec::new(),
    };
    let after = (1..=20).filter_map(|step| port.checked_add(step));
    start.into_iter().chain(after).collect()
}

/// The first alternative to `port` that `free` accepts.
pub fn free_alternative(port: u16, free: &dyn Fn(u16) -> bool) -> Option<u16> {
    alternatives(port).into_iter().find(|&p| free(p))
}

/// Explains a busy port from what holds it. `queues` are the system web
/// server's queues on that port, read when the holder is the System
/// process. `free` says whether another port could be used instead.
pub fn port_finding(
    port: u16,
    setting: &str,
    holders: &[Holder],
    queues: &[HttpQueue],
    free: &dyn Fn(u16) -> bool,
) -> Finding {
    let mut details = Vec::new();
    let mut actions = Vec::new();
    let mut who = Vec::new();
    for holder in holders {
        if holder.pid == SYSTEM_PID {
            let owners: Vec<&Holder> = queues.iter().flat_map(|q| &q.holders).collect();
            for queue in queues {
                for url in &queue.urls {
                    details.push(format!("Registered with HTTP.sys: {url}"));
                }
            }
            if owners.is_empty() {
                who.push(describe_holder(holder));
                if queues.is_empty() {
                    details.push(
                        "A program registered this port with Windows' web server; \
                         `netsh http show servicestate` lists which one."
                            .to_owned(),
                    );
                }
            }
            for owner in owners {
                who.push(format!("{} through HTTP.sys", describe_holder(owner)));
                stop_action(owner, &mut actions);
            }
            continue;
        }
        who.push(describe_holder(holder));
        if let Some(path) = &holder.path {
            details.push(format!("{}: {}", holder.name, path.display()));
        }
        stop_action(holder, &mut actions);
    }
    who.dedup();
    if let Some((section, key)) = split_setting(setting)
        && let Some(other) = free_alternative(port, free)
    {
        actions.push(Action::UsePort {
            section,
            key,
            port: other,
        });
    }
    let summary = if who.is_empty() {
        format!("Port {port} is already in use.")
    } else {
        format!("Port {port} is used by {}.", join(&who))
    };
    Finding {
        summary,
        details,
        actions,
    }
}

fn stop_action(holder: &Holder, actions: &mut Vec<Action>) {
    let action = match &holder.service {
        Some(service) => Action::StopService {
            name: service.clone(),
            label: service_label(service),
        },
        None if holder.pid == SYSTEM_PID || holder.pid == 0 => return,
        None => Action::EndProcess {
            pid: holder.pid,
            path: holder.path.clone(),
            name: if holder.name.is_empty() {
                format!("process {}", holder.pid)
            } else {
                holder.name.clone()
            },
        },
    };
    if !actions.contains(&action) {
        actions.push(action);
    }
}

fn join(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Checks a port with the system: `None` when it is free.
pub fn port(
    platform: &dyn Platform,
    port: u16,
    setting: &str,
    free: &dyn Fn(u16) -> bool,
) -> Option<Finding> {
    let holders = match platform.port_holders(Protocol::Tcp, port) {
        Ok(holders) if holders.is_empty() => return None,
        Ok(holders) => holders,
        // No way to ask the system: try the port itself.
        Err(_) => {
            if std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)).is_ok() {
                return None;
            }
            Vec::new()
        }
    };
    let queues = if holders.iter().any(|h| h.pid == SYSTEM_PID) {
        platform.http_queues(port).unwrap_or_default()
    } else {
        Vec::new()
    };
    Some(port_finding(port, setting, &holders, &queues, free))
}

/// Files a MariaDB or MySQL server keeps open in its data folder. Another
/// server holding them is the usual reason a second one cannot start.
const DATA_FILES: &[&str] = &[
    "ibdata1",
    "aria_log_control",
    "ib_logfile0",
    "ibtmp1",
    "mysql.ibd",
];

/// Finds another program holding the database's data folder.
pub fn data_locks(platform: &dyn Platform, data: &Path) -> Option<Finding> {
    let mut details = Vec::new();
    let mut holders: Vec<Holder> = Vec::new();
    for name in DATA_FILES {
        let file = data.join(name);
        if !file.is_file() {
            continue;
        }
        let Ok(lockers) = platform.file_lockers(&file) else {
            continue;
        };
        for holder in lockers {
            details.push(format!("{name} is open in {}", describe_holder(&holder)));
            if !holders.iter().any(|h| h.pid == holder.pid) {
                holders.push(holder);
            }
        }
    }
    lock_finding(data, &holders, details)
}

fn lock_finding(data: &Path, holders: &[Holder], details: Vec<String>) -> Option<Finding> {
    if holders.is_empty() {
        return None;
    }
    let who: Vec<String> = holders.iter().map(describe_holder).collect();
    let mut actions = Vec::new();
    for holder in holders {
        stop_action(holder, &mut actions);
    }
    Some(Finding {
        summary: format!(
            "The database's data folder {} is in use by {}.",
            data.display(),
            join(&who)
        ),
        details,
        actions,
    })
}

/// Lines in a server's log that explain a failure, case ignored.
const FAILURE_WORDS: &[&str] = &[
    "error",
    "fatal",
    "failed",
    "cannot",
    "can't",
    "could not",
    "unable",
    "denied",
    "in use",
    "no such file",
    "not found",
    "abort",
    "panic",
];

/// The newest lines of the log files that look like the cause of a failure;
/// the last lines of the first log when none do.
pub fn relevant_lines(logs: &[PathBuf], most: usize) -> Vec<String> {
    let mut relevant = Vec::new();
    let mut fallback = Vec::new();
    for log in logs {
        let lines = this_run(tail(log, 64 * 1024));
        if fallback.is_empty() {
            let start = lines.len().saturating_sub(most);
            fallback = lines[start..].to_vec();
        }
        for line in lines {
            let lower = line.to_ascii_lowercase();
            if FAILURE_WORDS.iter().any(|word| lower.contains(word)) {
                relevant.push(line);
            }
        }
    }
    if relevant.is_empty() {
        return fallback;
    }
    newest_distinct(relevant, most)
}

/// The supervisor's notes in a server's output log: `[<time> supervisor] ...`.
fn note(line: &str) -> Option<&str> {
    let rest = line.strip_prefix('[')?;
    let (_, message) = rest.split_once(" supervisor] ")?;
    Some(message)
}

/// The lines of the latest run: after the note that ended the run before
/// (the log is kept across runs), without the supervisor's own notes, which
/// the finding already says in its own words.
fn this_run(lines: Vec<String>) -> Vec<String> {
    let mut seen_start = false;
    let mut cut = 0;
    for (index, line) in lines.iter().enumerate().rev() {
        match note(line) {
            Some(message) if message.starts_with("starting ") => seen_start = true,
            Some(message)
                if seen_start && (message.starts_with("gave up") || message == "stopped") =>
            {
                cut = index + 1;
                break;
            }
            _ => {}
        }
    }
    lines
        .into_iter()
        .skip(cut)
        .filter(|line| note(line).is_none())
        .collect()
}

/// The last `most` distinct lines, in their order: a server restarted
/// five times writes the same complaint five times.
fn newest_distinct(lines: Vec<String>, most: usize) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for line in lines.into_iter().rev() {
        if kept.len() == most {
            break;
        }
        if !kept.contains(&line) {
            kept.push(line);
        }
    }
    kept.reverse();
    kept
}

/// The last `bytes` of a text file, as trimmed, non-empty lines.
fn tail(path: &Path, bytes: u64) -> Vec<String> {
    let Ok(mut file) = fs::File::open(path) else {
        return Vec::new();
    };
    let length = file.metadata().map(|m| m.len()).unwrap_or(0);
    let skip = length.saturating_sub(bytes);
    if file.seek(SeekFrom::Start(skip)).is_err() {
        return Vec::new();
    }
    let mut raw = Vec::new();
    if file.read_to_end(&mut raw).is_err() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&raw);
    let mut lines: Vec<String> = text
        .lines()
        .map(|line| line.trim_end().to_owned())
        .filter(|line| !line.trim().is_empty())
        .collect();
    // The first line may be cut in the middle.
    if skip > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    lines
}

/// What a Windows exit code says about why a program ended at once.
fn exit_meaning(code: i32) -> Option<&'static str> {
    // NTSTATUS values arrive as negative i32 numbers.
    match code as u32 {
        0xC000_0135 => Some(
            "A DLL it needs is missing (0xC0000135). Most servers built with Visual C++ need the latest Microsoft Visual C++ Redistributable (x64).",
        ),
        0xC000_007B => Some(
            "It cannot load one of its DLLs (0xC000007B): a 32-bit DLL in a 64-bit server, or the other way round.",
        ),
        0xC000_0139 => Some(
            "A DLL it uses is the wrong version (0xC0000139): a newer Visual C++ Redistributable usually fixes this.",
        ),
        0xC000_0005 => Some("It crashed (access violation, 0xC0000005)."),
        0xC000_0409 => Some("It stopped itself after detecting a problem (0xC0000409)."),
        0xC000_0022 => {
            Some("Windows denied it access (0xC0000022): antivirus software may be blocking it.")
        }
        _ => None,
    }
}

/// Explains a server that stopped and could not be started again.
/// `exe` is the program it runs, when known; `logs` are its output and
/// its own error log, newest evidence last.
pub fn exited(name: &str, exe: Option<&Path>, code: Option<i32>, logs: &[PathBuf]) -> Finding {
    let mut details = Vec::new();
    let mut actions = Vec::new();
    let summary = if let Some(exe) = exe.filter(|exe| !exe.is_file()) {
        // Present when the stack prepared it: something removed it since.
        details.push(format!("Missing: {}", exe.display()));
        actions.push(Action::Manual {
            text: "Check your antivirus software's quarantine for this file and restore it, or add the stack folder to its exclusions, then install the version again.".to_owned(),
        });
        format!(
            "{name} cannot run because {} is gone; antivirus software may have removed it.",
            exe.file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
        )
    } else if let Some(meaning) = code.and_then(exit_meaning) {
        format!("{name} stopped and would not stay running. {meaning}")
    } else {
        match code {
            Some(code) => format!("{name} stopped and would not stay running (exit code {code})."),
            None => format!("{name} stopped and would not stay running."),
        }
    };
    details.extend(relevant_lines(logs, 6));
    for log in logs.iter().filter(|log| log.is_file()) {
        actions.push(Action::ReadLog { path: log.clone() });
    }
    Finding {
        summary,
        details,
        actions,
    }
}

/// Firefox profiles that ignore the Windows certificate store, where the
/// stack's certificate authority is trusted. `profiles` is Firefox's
/// `Profiles` folder. Firefox reads the Windows store unless
/// `security.enterprise_roots.enabled` is set to false.
pub fn firefox(profiles: &Path) -> Option<Finding> {
    let entries = fs::read_dir(profiles).ok()?;
    let mut off = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let prefs = entry.path().join("prefs.js");
        let Ok(text) = fs::read_to_string(&prefs) else {
            continue;
        };
        if ignores_windows_store(&text) {
            off.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    if off.is_empty() {
        return None;
    }
    Some(Finding {
        summary: "Firefox does not use the Windows certificate store, so it warns on the stack's HTTPS addresses.".to_owned(),
        details: off
            .iter()
            .map(|profile| format!("Firefox profile {profile}"))
            .collect(),
        actions: vec![Action::Manual {
            text: "In Firefox open about:config, set security.enterprise_roots.enabled to true, and restart Firefox.".to_owned(),
        }],
    })
}

fn ignores_windows_store(prefs: &str) -> bool {
    prefs.lines().any(|line| {
        let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
        compact.starts_with("user_pref(\"security.enterprise_roots.enabled\",false)")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn holder(pid: u32, name: &str, path: Option<&str>, service: Option<&str>) -> Holder {
        Holder {
            pid,
            name: name.to_owned(),
            path: path.map(PathBuf::from),
            service: service.map(str::to_owned),
        }
    }

    #[test]
    fn names_skype_and_offers_another_port() {
        let skype = holder(4312, "Skype.exe", None, None);
        let finding = port_finding(80, "[apache] port", &[skype], &[], &|p| p != 8080);
        assert_eq!(
            finding.summary,
            "Port 80 is used by Skype (Skype.exe, PID 4312)."
        );
        assert_eq!(
            finding.actions,
            vec![
                Action::EndProcess {
                    pid: 4312,
                    name: "Skype.exe".into(),
                    path: None,
                },
                Action::UsePort {
                    section: "apache".into(),
                    key: "port".into(),
                    port: 8000
                },
            ]
        );
    }

    #[test]
    fn finds_iis_behind_the_system_process() {
        let system = holder(4, "System", None, None);
        let queue = HttpQueue {
            holders: vec![holder(
                3020,
                "svchost.exe",
                Some(r"C:\Windows\System32\svchost.exe"),
                Some("W3SVC"),
            )],
            urls: vec!["HTTP://*:80/".into()],
        };
        let finding = port_finding(80, "[apache] port", &[system], &[queue], &|_| true);
        assert_eq!(
            finding.summary,
            "Port 80 is used by IIS (the W3SVC service, PID 3020) through HTTP.sys."
        );
        assert!(
            finding
                .details
                .contains(&"Registered with HTTP.sys: HTTP://*:80/".into())
        );
        assert!(matches!(&finding.actions[0], Action::StopService { name, .. } if name == "W3SVC"));
        assert!(finding.actions[0].describe().contains("net stop W3SVC"));
    }

    #[test]
    fn says_so_when_http_sys_does_not_name_the_owner() {
        let system = holder(4, "System", None, None);
        let finding = port_finding(443, "[apache] https_port", &[system], &[], &|_| true);
        assert!(finding.summary.contains("HTTP.sys"));
        assert!(finding.details[0].contains("netsh http show servicestate"));
        // Ending the System process is never offered.
        assert!(
            !finding
                .actions
                .iter()
                .any(|a| matches!(a, Action::EndProcess { .. }))
        );
        assert!(matches!(
            finding.actions[0],
            Action::UsePort { port: 8443, .. }
        ));
    }

    #[test]
    fn names_the_stack_a_server_comes_from() {
        let mysql = holder(
            7001,
            "mysqld.exe",
            Some(r"C:\xampp\mysql\bin\mysqld.exe"),
            None,
        );
        let finding = port_finding(3306, "[database] port", &[mysql], &[], &|_| true);
        assert_eq!(
            finding.summary,
            "Port 3306 is used by MySQL from XAMPP (mysqld.exe, PID 7001)."
        );
        assert!(matches!(
            finding.actions[1],
            Action::UsePort { port: 3307, .. }
        ));
        let service = holder(7002, "mysqld.exe", None, Some("MySQL80"));
        assert_eq!(
            describe_holder(&service),
            "MySQL 8.0 (the MySQL80 service, PID 7002)"
        );
    }

    #[test]
    fn offers_no_port_when_none_is_free() {
        let other = holder(9, "x.exe", None, None);
        let finding = port_finding(18082, "[apache] port", &[other], &[], &|_| false);
        assert!(
            !finding
                .actions
                .iter()
                .any(|a| matches!(a, Action::UsePort { .. }))
        );
        assert_eq!(free_alternative(18082, &|p| p == 18085), Some(18085));
    }

    #[test]
    fn reports_who_locks_the_data_folder() {
        let xampp = holder(
            5150,
            "mysqld.exe",
            Some(r"C:\xampp\mysql\bin\mysqld.exe"),
            None,
        );
        let finding = lock_finding(
            Path::new("data/mariadb"),
            &[xampp],
            vec!["ibdata1 is open".into()],
        )
        .unwrap();
        assert!(finding.summary.contains("MySQL from XAMPP"));
        assert!(matches!(
            finding.actions[0],
            Action::EndProcess { pid: 5150, .. }
        ));
        assert!(lock_finding(Path::new("x"), &[], Vec::new()).is_none());
    }

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("haskone-diagnosis-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn picks_the_lines_that_explain_an_exit() {
        let dir = scratch("exit");
        let log = dir.join("apache-error.log");
        fs::write(
            &log,
            "[notice] AH00094: Command line: 'httpd'\n\
             [error] AH00072: make_sock: could not bind to address 0.0.0.0:80\n\
             [notice] waiting\n\
             AH00015: Unable to open logs\n",
        )
        .unwrap();
        let exe = dir.join("httpd.exe");
        fs::write(&exe, b"").unwrap();
        let finding = exited(
            "apache",
            Some(&exe),
            Some(1),
            &[log.clone(), dir.join("none.log")],
        );
        assert_eq!(
            finding.summary,
            "apache stopped and would not stay running (exit code 1)."
        );
        assert_eq!(finding.details.len(), 2);
        assert!(finding.details[0].contains("could not bind"));
        assert_eq!(finding.actions, vec![Action::ReadLog { path: log }]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn explains_a_missing_dll_and_a_removed_program() {
        let dir = scratch("dll");
        let exe = dir.join("mariadbd.exe");
        fs::write(&exe, b"").unwrap();
        let finding = exited("database", Some(&exe), Some(0xC000_0135_u32 as i32), &[]);
        assert!(finding.summary.contains("Visual C++ Redistributable"));
        fs::remove_file(&exe).unwrap();
        let finding = exited("database", Some(&exe), Some(1), &[]);
        assert!(finding.summary.contains("antivirus"));
        assert!(finding.details[0].starts_with("Missing: "));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn reads_only_the_latest_run() {
        let log = [
            "[2026-12-22 12:19:30 supervisor] starting php-cgi.exe",
            "old error",
            "[2026-12-22 12:19:46 supervisor] gave up: it stopped 5 times",
            "[2026-12-22 12:21:34 supervisor] starting php-cgi.exe",
            "new error",
            "[2026-12-22 12:21:35 supervisor] exited with code 1",
            "[2026-12-22 12:21:36 supervisor] gave up: cannot start php-cgi.exe",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(this_run(log), vec!["new error"]);
        let plain = ["a", "b"].map(String::from).to_vec();
        assert_eq!(this_run(plain.clone()), plain);
    }

    #[test]
    fn keeps_each_repeated_line_once() {
        let lines = ["a error", "b error", "a error", "c error"]
            .map(String::from)
            .to_vec();
        assert_eq!(
            newest_distinct(lines.clone(), 6),
            vec!["b error", "a error", "c error"]
        );
        assert_eq!(newest_distinct(lines, 2), vec!["a error", "c error"]);
    }

    #[test]
    fn falls_back_to_the_last_lines() {
        let dir = scratch("tail");
        let log = dir.join("php-1.log");
        fs::write(&log, "one\ntwo\nthree\n").unwrap();
        assert_eq!(relevant_lines(&[log], 2), vec!["two", "three"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn finds_firefox_profiles_that_ignore_the_windows_store() {
        let dir = scratch("firefox");
        let off = dir.join("abc.default-release");
        let on = dir.join("def.dev");
        fs::create_dir_all(&off).unwrap();
        fs::create_dir_all(&on).unwrap();
        fs::write(
            off.join("prefs.js"),
            "user_pref(\"security.enterprise_roots.enabled\", false);\n",
        )
        .unwrap();
        fs::write(
            on.join("prefs.js"),
            "user_pref(\"security.enterprise_roots.enabled\", true);\n",
        )
        .unwrap();
        let finding = firefox(&dir).unwrap();
        assert_eq!(finding.details, vec!["Firefox profile abc.default-release"]);
        fs::remove_dir_all(&off).unwrap();
        assert!(firefox(&dir).is_none());
        assert!(firefox(&dir.join("missing")).is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn reads_setting_labels() {
        assert_eq!(
            split_setting("[apache] https_port"),
            Some(("apache".into(), "https_port".into()))
        );
        assert_eq!(split_setting("port"), None);
    }

    #[test]
    fn reads_supervisor_notes_with_and_without_the_utc_mark() {
        assert_eq!(
            note("[2026-12-22 12:19:46 supervisor] gave up"),
            Some("gave up")
        );
        assert_eq!(
            note("[2026-12-23 18:06:41 UTC supervisor] stopped"),
            Some("stopped")
        );
        assert_eq!(note("2026-12-23 12:06:41 0 [Note] Shutdown complete"), None);
    }
}
