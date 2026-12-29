//! The operating-system layer for the dev-environment module
//! (docs/project/phase-1-plan.md, sections 3 and 4).
//!
//! `haskone-core` talks to the OS only through [`Platform`]. Each OS gets
//! one implementation: Windows calls the Win32 API directly (`win32.rs`);
//! macOS and Linux follow in phase 2. The engine crates do not depend on
//! the task manager's `argus-*` crates (`scripts/tests/engine-boundary.test.mjs`). Calls an
//! implementation does not have yet answer [`Error::Unsupported`], and
//! [`Unsupported`] is the implementation that has none.

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

#[cfg(windows)]
mod name_cache;
#[cfg(windows)]
mod win32;
#[cfg(windows)]
mod windows;

/// The addresses the system's name cache holds for `host`, so that an open
/// connection can be told by name. Nothing is sent: a name no program on
/// this computer looked up lately has none.
pub fn cached_addresses(host: &str) -> Vec<std::net::IpAddr> {
    #[cfg(windows)]
    {
        name_cache::addresses(host)
    }
    #[cfg(not(windows))]
    {
        let _ = host;
        Vec::new()
    }
}

/// A process that holds something: a listening port or an open file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    pub pid: u32,
    /// Executable name, such as `httpd.exe`. Empty when the process could not be opened.
    pub name: String,
    pub path: Option<PathBuf>,
    /// The OS service the process belongs to, when it is one (`W3SVC`, `MySQL80`).
    pub service: Option<String>,
}

impl fmt::Display for Holder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.name.is_empty(), &self.service) {
            (_, Some(service)) => write!(f, "the {service} service (PID {})", self.pid),
            (true, None) => write!(f, "process {}", self.pid),
            (false, None) => write!(f, "{} (PID {})", self.name, self.pid),
        }
    }
}

/// One of the system web server's (HTTP.sys on Windows) request queues: the
/// processes serving it and the addresses they registered. Port 80 belongs
/// to the System process when one of these registered it, so this is how to
/// tell that IIS, not Windows itself, holds the port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpQueue {
    pub holders: Vec<Holder>,
    pub urls: Vec<String>,
}

/// Reads the request queues out of `netsh http show servicestate view=requestq`.
/// Only labels-free parts are read (`ID: <pid>,` and the URLs), so a
/// translated Windows gives the same result. Returns each queue's process
/// IDs and URLs.
pub fn parse_http_queues(text: &str) -> Vec<(Vec<u32>, Vec<String>)> {
    let mut queues: Vec<(Vec<u32>, Vec<String>)> = Vec::new();
    for line in text.lines() {
        let starts_block = !line.is_empty()
            && !line.starts_with(char::is_whitespace)
            && !line.starts_with('-')
            && line.contains(':')
            && !line.trim_end().ends_with(':');
        // The header ("Snapshot of HTTP service state (...):") ends in a colon;
        // each queue starts at an unindented "<label>: <name>" line.
        if starts_block {
            queues.push((Vec::new(), Vec::new()));
        }
        let Some((pids, urls)) = queues.last_mut() else {
            continue;
        };
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("ID: ")
            && let Some((digits, _)) = rest.split_once(',')
            && let Ok(pid) = digits.trim().parse::<u32>()
        {
            pids.push(pid);
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("http://") || lower.starts_with("https://") {
            urls.push(trimmed.to_owned());
        }
    }
    queues.retain(|(pids, urls)| !pids.is_empty() || !urls.is_empty());
    queues
}

/// The port an HTTP.sys URL listens on: `HTTP://*:80/x/` gives 80,
/// `https://+/` the scheme's default.
pub fn url_port(url: &str) -> Option<u16> {
    let lower = url.to_ascii_lowercase();
    let (rest, default) = match lower.strip_prefix("https://") {
        Some(rest) => (rest, 443),
        None => (lower.strip_prefix("http://")?, 80),
    };
    let authority = rest.split('/').next().unwrap_or_default();
    // Skip an IPv6 literal's colons: `[::1]:8080`.
    let after_host = match authority.rfind(']') {
        Some(end) => &authority[end + 1..],
        None => authority,
    };
    match after_host.rsplit_once(':') {
        Some((_, port)) => port.parse().ok(),
        None => Some(default),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    Tcp,
    Udp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// This OS has no implementation of the call yet.
    Unsupported(&'static str),
    /// The call needs the privileged helper, which the user declined or is not installed.
    NeedsHelper,
    Failed(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported(what) => write!(f, "{what} is not supported on this system yet"),
            Self::NeedsHelper => f.write_str("this change needs administrator approval"),
            Self::Failed(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/// A started program and every process it starts in turn. Ending the group
/// ends all of them; dropping it does too, so no server outlives the
/// supervisor that started it.
pub trait ProcessGroup: Send {
    fn terminate(&self) -> Result<()>;

    /// What the group's processes use: the processor time of all of them
    /// since the group began (ended ones included), and the working sets of
    /// those still running. None where it cannot be read.
    fn usage(&self) -> Option<Usage> {
        None
    }
}

/// A process group's use of the machine (`ProcessGroup::usage`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Usage {
    /// Processor time, user and kernel together.
    pub cpu: std::time::Duration,
    /// Working set in bytes.
    pub memory: u64,
}

/// Called when the user interrupts the program (Ctrl+C, closing the console).
pub type InterruptHandler = Box<dyn Fn() + Send + Sync>;

/// Everything the dev-environment module needs from the operating system.
pub trait Platform: Send + Sync {
    /// Processes listening on `port`. More than one is possible (IPv4 and IPv6).
    fn port_holders(&self, protocol: Protocol, port: u16) -> Result<Vec<Holder>>;

    /// The system web server's request queues with an address on `port`.
    /// Needs no administrator rights.
    fn http_queues(&self, _port: u16) -> Result<Vec<HttpQueue>> {
        Err(Error::Unsupported(
            "reading the system web server's addresses",
        ))
    }

    /// Processes with `path` open in a way that blocks other programs.
    fn file_lockers(&self, path: &Path) -> Result<Vec<Holder>>;

    /// The executable of a running process, or `None` when no such process runs.
    fn process_path(&self, pid: u32) -> Result<Option<PathBuf>>;

    /// Ends a process the user chose to end, after checking it still runs
    /// `expected` (a process ID can be reused once its process ends). Only
    /// for a confirmed diagnosis action: it never ends the System process
    /// or this one.
    fn end_process(&self, _pid: u32, _expected: &Path) -> Result<()> {
        Err(Error::Unsupported("ending a process"))
    }

    /// Prepares a server's command before it is spawned: no console window,
    /// and no share in the supervisor's console signals, so Ctrl+C reaches
    /// only the supervisor, which then stops the servers in order.
    fn prepare(&self, command: &mut Command);

    /// Puts a just-started program and its future child processes in one group.
    fn contain(&self, child: &Child) -> Result<Box<dyn ProcessGroup>>;

    /// Runs `handler` instead of ending the program when the user interrupts it.
    fn on_interrupt(&self, handler: InterruptHandler) -> Result<()>;

    /// The system's hosts file. Only an elevated process may change it; the
    /// text it holds is edited by `haskone-core::hosts`.
    fn hosts_path(&self) -> Result<PathBuf>;

    /// Whether this process runs with administrator rights.
    fn is_elevated(&self) -> bool;

    /// Runs `exe` with administrator rights after the system asks the user
    /// (UAC on Windows), waits for it and returns its exit code.
    /// [`Error::NeedsHelper`] means the user declined.
    fn run_elevated(&self, exe: &Path, args: &[String]) -> Result<i32>;

    /// Whether this certificate (DER) is in the user's trusted root store.
    fn is_ca_trusted(&self, der: &[u8]) -> Result<bool>;

    /// Adds a root certificate (DER) to the user's trust store. The system
    /// may ask the user to confirm.
    fn trust_ca(&self, der: &[u8]) -> Result<()>;

    /// Removes a root certificate (DER) from the user's trust store.
    fn untrust_ca(&self, der: &[u8]) -> Result<()>;

    /// A command that runs `line` with the system's shell, as typed in a
    /// terminal: `sh -c` unless a system has its own.
    fn shell(&self, line: &str) -> Command {
        let mut command = Command::new("sh");
        command.arg("-c").arg(line);
        command
    }

    /// Starts `command` so that it outlives the caller and anything that
    /// ends the caller's process tree or console. Used to start the stack
    /// from a tool that stops its commands by force (Gui ends the whole
    /// tree at once when a preview closes).
    fn spawn_detached(&self, mut command: Command) -> std::io::Result<Child> {
        command.spawn()
    }
}

/// The placeholder for systems without an implementation yet.
#[derive(Debug, Default, Clone, Copy)]
pub struct Unsupported;

impl Platform for Unsupported {
    fn port_holders(&self, _: Protocol, _: u16) -> Result<Vec<Holder>> {
        Err(Error::Unsupported("finding which process uses a port"))
    }
    fn file_lockers(&self, _: &Path) -> Result<Vec<Holder>> {
        Err(Error::Unsupported("finding which process locks a file"))
    }
    fn process_path(&self, _: u32) -> Result<Option<PathBuf>> {
        Err(Error::Unsupported("looking up a process"))
    }
    fn prepare(&self, _: &mut Command) {}
    fn contain(&self, _: &Child) -> Result<Box<dyn ProcessGroup>> {
        Err(Error::Unsupported(
            "grouping a program with its child processes",
        ))
    }
    fn on_interrupt(&self, _: InterruptHandler) -> Result<()> {
        Err(Error::Unsupported("handling Ctrl+C"))
    }
    fn hosts_path(&self) -> Result<PathBuf> {
        Ok(PathBuf::from("/etc/hosts"))
    }
    fn is_elevated(&self) -> bool {
        false
    }
    fn run_elevated(&self, _: &Path, _: &[String]) -> Result<i32> {
        Err(Error::Unsupported("running a program as administrator"))
    }
    fn is_ca_trusted(&self, _: &[u8]) -> Result<bool> {
        Err(Error::Unsupported("reading the certificate trust store"))
    }
    fn trust_ca(&self, _: &[u8]) -> Result<()> {
        Err(Error::Unsupported("changing the certificate trust store"))
    }
    fn untrust_ca(&self, _: &[u8]) -> Result<()> {
        Err(Error::Unsupported("changing the certificate trust store"))
    }
}

/// The implementation for the running system.
pub fn current() -> Box<dyn Platform> {
    #[cfg(windows)]
    return Box::new(windows::Windows);
    #[cfg(not(windows))]
    return Box::new(Unsupported);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_explains_itself() {
        let error = Unsupported.port_holders(Protocol::Tcp, 80).unwrap_err();
        assert!(error.to_string().contains("port"));
    }

    #[test]
    fn holders_read_naturally() {
        let mut holder = Holder {
            pid: 4312,
            name: "httpd.exe".into(),
            path: None,
            service: None,
        };
        assert_eq!(holder.to_string(), "httpd.exe (PID 4312)");
        holder.service = Some("W3SVC".into());
        assert_eq!(holder.to_string(), "the W3SVC service (PID 4312)");
    }

    const SERVICE_STATE: &str = "\
Snapshot of HTTP service state (Request Queue View):
-----------------------------------------------------

Request queue name: Request queue is unnamed.
    Version: 2.0
    Number of active processes attached: 1
    Processes:
        ID: 2040, image: <?>
        Services: FDResPub
    URL groups:
    URL group ID: FE00000020000001
        Number of registered URLs: 1
        Registered URLs:
            HTTP://*:5357/FE022788-7B94-46F7-8236-CE1F11C7E2A0/
        Server session ID: FF00000010000001

Request queue name: DefaultAppPool
    Version: 2.0
    Processes:
        ID: 4312, image: C:\\Windows\\System32\\inetsrv\\w3wp.exe
    URL groups:
    URL group ID: 1D00000040000001
        Registered URLs:
            HTTP://*:80/
            HTTPS://+:443/
";

    #[test]
    fn reads_http_queues_without_their_labels() {
        let queues = parse_http_queues(SERVICE_STATE);
        assert_eq!(queues.len(), 2);
        assert_eq!(queues[0].0, vec![2040]);
        assert_eq!(queues[1].0, vec![4312]);
        assert_eq!(queues[1].1, vec!["HTTP://*:80/", "HTTPS://+:443/"]);
    }

    #[test]
    fn reads_the_port_of_an_http_sys_url() {
        assert_eq!(url_port("HTTP://*:5357/FE02/"), Some(5357));
        assert_eq!(url_port("https://+/"), Some(443));
        assert_eq!(url_port("http://localhost/x:1/"), Some(80));
        assert_eq!(url_port("http://[::1]:8080/"), Some(8080));
        assert_eq!(url_port("ftp://x:21/"), None);
    }

    #[cfg(windows)]
    #[test]
    fn finds_this_process() {
        let path = current().process_path(std::process::id()).unwrap().unwrap();
        assert_eq!(path, std::env::current_exe().unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn finds_the_holder_of_a_listening_port() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let holders = current().port_holders(Protocol::Tcp, port).unwrap();
        assert!(holders.iter().any(|h| h.pid == std::process::id()));
    }

    #[cfg(windows)]
    #[test]
    fn reads_the_trust_store_without_changing_it() {
        // Not a certificate at all, so certainly not a trusted one.
        assert!(!current().is_ca_trusted(b"not a certificate").unwrap());
    }

    #[cfg(windows)]
    #[test]
    fn finds_the_hosts_file() {
        assert!(current().hosts_path().unwrap().is_file());
    }

    #[cfg(windows)]
    #[test]
    fn ending_a_group_ends_the_program() {
        let platform = current();
        let mut command = Command::new("cmd");
        command.args(["/c", "ping -n 30 127.0.0.1 >nul"]);
        platform.prepare(&mut command);
        let mut child = command.spawn().unwrap();
        let group = platform.contain(&child).unwrap();
        group.terminate().unwrap();
        let status = child.wait().unwrap();
        assert!(!status.success());
    }

    #[cfg(windows)]
    #[test]
    fn ends_a_process_only_while_it_runs_the_expected_program() {
        let platform = current();
        let mut command = Command::new("cmd");
        command.args(["/c", "ping -n 30 127.0.0.1 >nul"]);
        platform.prepare(&mut command);
        let mut child = command.spawn().unwrap();
        let _group = platform.contain(&child).unwrap();
        let pid = child.id();
        let actual = platform.process_path(pid).unwrap().unwrap();
        // Another program under the same ID, as after the ID is reused.
        let error = platform
            .end_process(pid, Path::new(r"C:\Program Files\Other\other.exe"))
            .unwrap_err();
        assert!(error.to_string().contains("no longer"));
        assert!(child.try_wait().unwrap().is_none());
        // Case differences in the path do not matter on Windows.
        let upper = PathBuf::from(actual.to_string_lossy().to_uppercase());
        platform.end_process(pid, &upper).unwrap();
        assert!(!child.wait().unwrap().success());
        assert!(platform.end_process(4, Path::new("System")).is_err());
        assert!(platform.end_process(std::process::id(), &actual).is_err());
    }
}
