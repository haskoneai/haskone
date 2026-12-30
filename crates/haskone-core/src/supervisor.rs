//! Starts the stack's servers, waits until they accept connections, captures
//! their output, restarts them when they crash and stops them in order
//! (docs/project/phase-1-plan.md, section 4).
//!
//! Each program runs on a thread of its own. The supervisor reports what
//! happens as [`Event`]s and keeps a [`Status`] per program.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use haskone_platform::{Platform, ProcessGroup};

use crate::clock;

/// One server process the supervisor keeps running.
#[derive(Debug, Clone)]
pub struct Program {
    /// Short name shown to the user: `apache`, `php-1`, `database`.
    pub name: String,
    pub exe: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub cwd: Option<PathBuf>,
    /// Receives the program's standard output and error, and the supervisor's
    /// own notes about it.
    pub log: PathBuf,
    /// The program counts as started once it accepts connections on this port
    /// on 127.0.0.1.
    pub ready_port: Option<u16>,
    /// How to ask the program to stop before it is ended.
    pub stop: Option<StopCommand>,
    /// A command line run by the system's shell (`cmd` on Windows, `sh`
    /// elsewhere) instead of `exe` and `args`: workers.
    pub shell: Option<String>,
}

/// A separate command that stops a program gracefully, such as `mariadb-admin shutdown`.
#[derive(Debug, Clone)]
pub struct StopCommand {
    pub exe: PathBuf,
    pub args: Vec<String>,
}

/// Timing of start-up checks, restarts and stops.
#[derive(Debug, Clone)]
pub struct Policy {
    pub ready_timeout: Duration,
    pub stop_timeout: Duration,
    /// The first restart waits this long; each further one waits twice as long.
    pub first_backoff: Duration,
    pub max_backoff: Duration,
    /// The supervisor gives up on a program that crashes this often within `crash_window`.
    pub max_crashes: usize,
    pub crash_window: Duration,
    /// A log larger than this is moved to `<name>.log.1` when the supervisor starts.
    pub max_log_bytes: u64,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            ready_timeout: Duration::from_secs(60),
            stop_timeout: Duration::from_secs(15),
            first_backoff: Duration::from_secs(1),
            max_backoff: Duration::from_secs(30),
            max_crashes: 5,
            crash_window: Duration::from_secs(120),
            max_log_bytes: 10 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum State {
    Starting,
    Running,
    /// Waiting to start again after a crash.
    Restarting,
    Stopping,
    Stopped,
    /// Crashed too often, or could not be started at all.
    Failed {
        reason: String,
    },
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub name: String,
    #[serde(flatten)]
    pub state: State,
    pub pid: Option<u32>,
    pub port: Option<u16>,
    pub restarts: u32,
    /// The code of its last unexpected exit, which says why it ended.
    pub last_exit: Option<i32>,
    pub log: PathBuf,
    /// Processor time of the program and the processes it started, in
    /// milliseconds, since its current run began (`ProcessGroup::usage`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_ms: Option<u64>,
    /// Their working sets, in bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<u64>,
    /// When its current run began, in seconds since 1970 (UTC).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Started {
        name: String,
        pid: u32,
    },
    Ready {
        name: String,
    },
    /// The program ended on its own. `restart_in` is when it starts again.
    Exited {
        name: String,
        code: Option<i32>,
        restart_in: Option<Duration>,
    },
    GaveUp {
        name: String,
        reason: String,
    },
    Stopped {
        name: String,
    },
}

pub struct Supervisor {
    slots: Vec<Slot>,
    statuses: Arc<Mutex<Vec<Status>>>,
}

struct Slot {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Supervisor {
    /// Starts every program on its own thread, in order.
    pub fn start(
        programs: Vec<Program>,
        policy: Policy,
        platform: Arc<dyn Platform>,
        events: Sender<Event>,
    ) -> Self {
        let statuses = Arc::new(Mutex::new(
            programs
                .iter()
                .map(|p| Status {
                    name: p.name.clone(),
                    state: State::Starting,
                    pid: None,
                    port: p.ready_port,
                    restarts: 0,
                    last_exit: None,
                    log: p.log.clone(),
                    cpu_ms: None,
                    memory: None,
                    since: None,
                })
                .collect::<Vec<_>>(),
        ));
        let slots = programs
            .into_iter()
            .enumerate()
            .map(|(index, program)| {
                let stop = Arc::new(AtomicBool::new(false));
                let keeper = Keeper {
                    index,
                    program,
                    policy: policy.clone(),
                    platform: platform.clone(),
                    events: events.clone(),
                    statuses: statuses.clone(),
                    stop: stop.clone(),
                };
                let thread = std::thread::Builder::new()
                    .name(format!("supervise {}", keeper.program.name))
                    .spawn(move || keeper.run())
                    .expect("spawn a supervisor thread");
                Slot {
                    stop,
                    thread: Some(thread),
                }
            })
            .collect();
        Self { slots, statuses }
    }

    pub fn statuses(&self) -> Vec<Status> {
        self.statuses.lock().unwrap().clone()
    }

    /// Whether every program has stopped or failed, so nothing is left to supervise.
    pub fn finished(&self) -> bool {
        self.slots
            .iter()
            .all(|s| s.thread.as_ref().is_none_or(|t| t.is_finished()))
    }

    /// Stops the programs in reverse start order and waits for each.
    pub fn stop(mut self) {
        self.stop_all();
    }

    fn stop_all(&mut self) {
        for slot in self.slots.iter_mut().rev() {
            slot.stop.store(true, Ordering::SeqCst);
            if let Some(thread) = slot.thread.take() {
                let _ = thread.join();
            }
        }
    }
}

impl Drop for Supervisor {
    fn drop(&mut self) {
        self.stop_all();
    }
}

/// The thread that keeps one program running.
struct Keeper {
    index: usize,
    program: Program,
    policy: Policy,
    platform: Arc<dyn Platform>,
    events: Sender<Event>,
    statuses: Arc<Mutex<Vec<Status>>>,
    stop: Arc<AtomicBool>,
}

const POLL: Duration = Duration::from_millis(100);
/// How often a running program's processor time and memory are read.
const SAMPLE: Duration = Duration::from_secs(1);

impl Keeper {
    fn run(self) {
        rotate(&self.program.log, self.policy.max_log_bytes);
        let mut crashes: Vec<Instant> = Vec::new();
        let mut backoff = self.policy.first_backoff;
        loop {
            self.set(State::Starting, None);
            let (mut child, group) = match self.spawn() {
                Ok(started) => started,
                Err(reason) => return self.give_up(reason),
            };
            let pid = child.id();
            let started_at = Instant::now();
            self.set(State::Starting, Some(pid));
            self.send(Event::Started {
                name: self.program.name.clone(),
                pid,
            });
            let outcome = self.watch(&mut child, &group);
            match outcome {
                Outcome::StopRequested => {
                    self.set(State::Stopping, Some(pid));
                    self.shut_down(&mut child, group.as_deref());
                    self.note("stopped");
                    self.set(State::Stopped, None);
                    self.send(Event::Stopped {
                        name: self.program.name.clone(),
                    });
                    return;
                }
                Outcome::Exited(status) => {
                    // Whatever the program started is ended with it.
                    if let Some(group) = &group {
                        let _ = group.terminate();
                    }
                    let now = Instant::now();
                    // A program that ran well for a while starts over with
                    // a short wait (php-cgi also ends after a set number of
                    // requests by design).
                    if now.duration_since(started_at) > self.policy.crash_window {
                        backoff = self.policy.first_backoff;
                    }
                    crashes.retain(|t| now.duration_since(*t) < self.policy.crash_window);
                    crashes.push(now);
                    self.note(&format!("exited with {}", describe(status)));
                    self.statuses.lock().unwrap()[self.index].last_exit = status.code();
                    if crashes.len() >= self.policy.max_crashes {
                        let reason = format!(
                            "it stopped {} times within {} seconds; the last exit was {}",
                            crashes.len(),
                            self.policy.crash_window.as_secs(),
                            describe(status)
                        );
                        self.send(Event::Exited {
                            name: self.program.name.clone(),
                            code: status.code(),
                            restart_in: None,
                        });
                        return self.give_up(reason);
                    }
                    self.send(Event::Exited {
                        name: self.program.name.clone(),
                        code: status.code(),
                        restart_in: Some(backoff),
                    });
                    self.set(State::Restarting, None);
                    self.bump_restarts();
                    if !self.sleep(backoff) {
                        self.set(State::Stopped, None);
                        self.send(Event::Stopped {
                            name: self.program.name.clone(),
                        });
                        return;
                    }
                    backoff = (backoff * 2).min(self.policy.max_backoff);
                }
            }
        }
    }

    fn spawn(&self) -> Result<(Child, Option<Box<dyn ProcessGroup>>), String> {
        let program = &self.program;
        let log = open_log(&program.log)
            .map_err(|e| format!("cannot open the log {}: {e}", program.log.display()))?;
        let mut command = match &program.shell {
            Some(line) => self.platform.shell(line),
            None => {
                let mut command = Command::new(&program.exe);
                command.args(&program.args);
                command
            }
        };
        command
            .envs(program.env.iter().map(|(k, v)| (k, v)))
            // OpenSSL writes every TLS session key to the file this names.
            // Security software sets it machine-wide to inspect browser
            // traffic; the servers' keys stay with the servers.
            .env_remove("SSLKEYLOGFILE")
            .stdin(Stdio::null())
            .stdout(log.try_clone().map_err(|e| e.to_string())?)
            .stderr(log);
        if let Some(cwd) = &program.cwd {
            command.current_dir(cwd);
        }
        self.platform.prepare(&mut command);
        match &program.shell {
            Some(line) => self.note(&format!("starting {line}")),
            None => self.note(&format!("starting {}", program.exe.display())),
        }
        let child = command
            .spawn()
            .map_err(|e| format!("cannot start {}: {e}", program.exe.display()))?;
        // Without a group, stopping ends only the program itself.
        let group = self.platform.contain(&child).ok();
        Ok((child, group))
    }

    fn watch(&self, child: &mut Child, group: &Option<Box<dyn ProcessGroup>>) -> Outcome {
        let started = Instant::now();
        self.began();
        let mut sampled = Instant::now();
        let mut ready = self.program.ready_port.is_none();
        let mut noted = false;
        if ready {
            self.set(State::Running, Some(child.id()));
            self.send(Event::Ready {
                name: self.program.name.clone(),
            });
        }
        loop {
            if self.stop.load(Ordering::SeqCst) {
                return Outcome::StopRequested;
            }
            if let Ok(Some(status)) = child.try_wait() {
                self.measured(None);
                return Outcome::Exited(status);
            }
            if sampled.elapsed() >= SAMPLE {
                sampled = Instant::now();
                self.measured(group.as_ref().and_then(|g| g.usage()));
            }
            if !ready
                && let Some(port) = self.program.ready_port
                && accepts(port)
            {
                ready = true;
                self.note(&format!("ready on port {port}"));
                self.set(State::Running, Some(child.id()));
                self.send(Event::Ready {
                    name: self.program.name.clone(),
                });
            }
            if !ready && !noted && started.elapsed() > self.policy.ready_timeout {
                self.note(&format!(
                    "not accepting connections after {} seconds; still waiting",
                    self.policy.ready_timeout.as_secs()
                ));
                // Report once, then keep waiting: slow first starts (a large
                // database recovering, a PC asleep meanwhile) are not failures.
                noted = true;
            }
            std::thread::sleep(POLL);
        }
    }

    /// Asks the program to stop, then ends it if it does not.
    fn shut_down(&self, child: &mut Child, group: Option<&dyn ProcessGroup>) {
        if let Some(stop) = &self.program.stop {
            let mut command = Command::new(&stop.exe);
            command.args(&stop.args).stdin(Stdio::null());
            // What the stop command says belongs in the program's log: it
            // explains a stop that does not work.
            match open_log(&self.program.log).and_then(|log| Ok((log.try_clone()?, log))) {
                Ok((out, err)) => command.stdout(out).stderr(err),
                Err(_) => command.stdout(Stdio::null()).stderr(Stdio::null()),
            };
            self.note(&format!("asking it to stop: {}", stop.exe.display()));
            self.platform.prepare(&mut command);
            match command.status() {
                Ok(_) => {
                    let deadline = Instant::now() + self.policy.stop_timeout;
                    while Instant::now() < deadline {
                        if let Ok(Some(_)) = child.try_wait() {
                            if let Some(group) = group {
                                let _ = group.terminate();
                            }
                            return;
                        }
                        std::thread::sleep(POLL);
                    }
                    self.note("did not stop in time; ending it");
                }
                Err(e) => self.note(&format!("cannot run the stop command: {e}")),
            }
        }
        match group {
            Some(group) if group.terminate().is_ok() => {}
            _ => {
                let _ = child.kill();
            }
        }
        let _ = child.wait();
    }

    /// Sleeps, returning false at once when a stop is requested.
    fn sleep(&self, duration: Duration) -> bool {
        let deadline = Instant::now() + duration;
        while Instant::now() < deadline {
            if self.stop.load(Ordering::SeqCst) {
                return false;
            }
            std::thread::sleep(POLL.min(deadline - Instant::now()));
        }
        !self.stop.load(Ordering::SeqCst)
    }

    fn give_up(&self, reason: String) {
        self.note(&format!("gave up: {reason}"));
        self.set(
            State::Failed {
                reason: reason.clone(),
            },
            None,
        );
        self.send(Event::GaveUp {
            name: self.program.name.clone(),
            reason,
        });
    }

    fn set(&self, state: State, pid: Option<u32>) {
        let mut statuses = self.statuses.lock().unwrap();
        statuses[self.index].state = state;
        statuses[self.index].pid = pid;
    }

    /// Marks the start of a run: its time, and no usage measured yet.
    fn began(&self) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let mut statuses = self.statuses.lock().unwrap();
        statuses[self.index].since = Some(now);
        statuses[self.index].cpu_ms = None;
        statuses[self.index].memory = None;
    }

    fn measured(&self, usage: Option<haskone_platform::Usage>) {
        let mut statuses = self.statuses.lock().unwrap();
        let status = &mut statuses[self.index];
        status.cpu_ms = usage.map(|u| u64::try_from(u.cpu.as_millis()).unwrap_or(u64::MAX));
        status.memory = usage.map(|u| u.memory);
    }

    fn bump_restarts(&self) {
        self.statuses.lock().unwrap()[self.index].restarts += 1;
    }

    fn send(&self, event: Event) {
        let _ = self.events.send(event);
    }

    /// Writes the supervisor's own line into the program's log. The time is
    /// marked UTC: the servers' own lines beside it are mostly local time.
    fn note(&self, message: &str) {
        if let Ok(mut log) = open_log(&self.program.log) {
            let _ = writeln!(log, "[{} UTC supervisor] {message}", clock::now_utc());
        }
    }
}

enum Outcome {
    StopRequested,
    Exited(ExitStatus),
}

fn describe(status: ExitStatus) -> String {
    match status.code() {
        Some(code) => exit_code(code),
        None => "no exit code".to_owned(),
    }
}

/// An exit code as the system documents it: Windows status codes, which
/// arrive negative, in hex (`code 0xC0000135`).
pub fn exit_code(code: i32) -> String {
    if cfg!(windows) && code < 0 {
        format!("code 0x{:08X}", code as u32)
    } else {
        format!("code {code}")
    }
}

fn accepts(port: u16) -> bool {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    TcpStream::connect_timeout(&address, Duration::from_millis(200)).is_ok()
}

fn open_log(path: &PathBuf) -> std::io::Result<File> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    OpenOptions::new().create(true).append(true).open(path)
}

fn rotate(path: &PathBuf, max_bytes: u64) {
    if fs::metadata(path).is_ok_and(|m| m.len() > max_bytes) {
        let mut old = path.clone().into_os_string();
        old.push(".1");
        let _ = fs::rename(path, old);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    fn shell(script: &str) -> (PathBuf, Vec<String>) {
        if cfg!(windows) {
            ("cmd".into(), vec!["/c".into(), script.into()])
        } else {
            ("sh".into(), vec!["-c".into(), script.into()])
        }
    }

    fn quick() -> Policy {
        Policy {
            first_backoff: Duration::from_millis(10),
            max_backoff: Duration::from_millis(20),
            max_crashes: 3,
            ..Policy::default()
        }
    }

    fn program(dir: &std::path::Path, script: &str) -> Program {
        let (exe, args) = shell(script);
        Program {
            name: "test".into(),
            exe,
            args,
            env: Vec::new(),
            cwd: None,
            log: dir.join("test.log"),
            ready_port: None,
            stop: None,
            shell: None,
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("haskone-supervisor-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn restarts_a_crashing_program_then_gives_up() {
        let dir = scratch("crash");
        let (tx, rx) = mpsc::channel();
        let supervisor = Supervisor::start(
            vec![program(&dir, "echo boom && exit 3")],
            quick(),
            Arc::from(haskone_platform::current()),
            tx,
        );
        let events: Vec<Event> = rx
            .iter()
            .take_while(|e| !matches!(e, Event::GaveUp { .. }))
            .collect();
        let restarts = events
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    Event::Exited {
                        restart_in: Some(_),
                        ..
                    }
                )
            })
            .count();
        assert_eq!(restarts, 2);
        assert!(
            events
                .iter()
                .all(|e| !matches!(e, Event::Exited { code: Some(c), .. } if *c != 3))
        );
        let status = &supervisor.statuses()[0];
        assert!(matches!(status.state, State::Failed { .. }));
        assert_eq!(status.restarts, 2);
        let log = fs::read_to_string(dir.join("test.log")).unwrap();
        assert_eq!(log.matches("boom").count(), 3);
        assert!(log.contains("gave up"));
        drop(supervisor);
        let _ = fs::remove_dir_all(dir);
    }

    /// A server that answers only after the ready timeout still counts as
    /// running once it does.
    #[test]
    fn a_slow_server_becomes_ready_after_the_timeout() {
        let dir = scratch("slow");
        let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = free.local_addr().unwrap().port();
        drop(free);
        let long = if cfg!(windows) {
            "ping -n 30 127.0.0.1 >nul"
        } else {
            "sleep 30"
        };
        let mut slow = program(&dir, long);
        slow.ready_port = Some(port);
        let (tx, rx) = mpsc::channel();
        let supervisor = Supervisor::start(
            vec![slow],
            Policy {
                ready_timeout: Duration::from_millis(50),
                ..quick()
            },
            Arc::from(haskone_platform::current()),
            tx,
        );
        assert!(matches!(rx.recv().unwrap(), Event::Started { .. }));
        let log = dir.join("test.log");
        let asked = Instant::now();
        while !fs::read_to_string(&log).is_ok_and(|t| t.contains("still waiting")) {
            assert!(asked.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(20));
        }
        let _server = std::net::TcpListener::bind(("127.0.0.1", port)).unwrap();
        let event = rx.recv_timeout(Duration::from_secs(20)).unwrap();
        assert!(matches!(event, Event::Ready { .. }));
        assert_eq!(supervisor.statuses()[0].state, State::Running);
        supervisor.stop();
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn stops_a_running_program() {
        let dir = scratch("stop");
        let long = if cfg!(windows) {
            "ping -n 30 127.0.0.1 >nul"
        } else {
            "sleep 30"
        };
        let (tx, rx) = mpsc::channel();
        let supervisor = Supervisor::start(
            vec![program(&dir, long)],
            quick(),
            Arc::from(haskone_platform::current()),
            tx,
        );
        assert!(matches!(rx.recv().unwrap(), Event::Started { .. }));
        assert!(matches!(rx.recv().unwrap(), Event::Ready { .. }));
        let started = Instant::now();
        supervisor.stop();
        assert!(started.elapsed() < Duration::from_secs(5));
        assert!(rx.iter().any(|e| matches!(e, Event::Stopped { .. })));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_missing_program_fails_with_a_reason() {
        let dir = scratch("missing");
        let (tx, rx) = mpsc::channel();
        let mut missing = program(&dir, "");
        missing.exe = dir.join("no-such-server.exe");
        let supervisor = Supervisor::start(
            vec![missing],
            quick(),
            Arc::from(haskone_platform::current()),
            tx,
        );
        match rx.recv().unwrap() {
            Event::GaveUp { reason, .. } => assert!(reason.contains("no-such-server")),
            other => panic!("unexpected {other:?}"),
        }
        drop(supervisor);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn waits_for_the_ready_port() {
        let dir = scratch("ready");
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let long = if cfg!(windows) {
            "ping -n 30 127.0.0.1 >nul"
        } else {
            "sleep 30"
        };
        let mut server = program(&dir, long);
        server.ready_port = Some(port);
        let (tx, rx) = mpsc::channel();
        let supervisor = Supervisor::start(
            vec![server],
            quick(),
            Arc::from(haskone_platform::current()),
            tx,
        );
        assert!(matches!(rx.recv().unwrap(), Event::Started { .. }));
        assert!(matches!(rx.recv().unwrap(), Event::Ready { .. }));
        assert_eq!(supervisor.statuses()[0].state, State::Running);
        supervisor.stop();
        let _ = fs::remove_dir_all(dir);
    }
}
