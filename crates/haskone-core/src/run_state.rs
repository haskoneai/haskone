//! What a part's run folder (`Part::run_dir`) says about it: whether its supervisor runs,
//! whether a start is under way, and each server's state. The command line
//! writes these files (`start`, `start-detached`); the app reads them, so
//! the stack does not depend on the window that started it.

use std::fs;
use std::path::Path;

use haskone_platform::Platform;
use serde::Deserialize;

use crate::part::Part;

/// One server as the supervisor last reported it (`run/status.json`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerState {
    pub name: String,
    /// `starting`, `running`, `restarting`, `stopping`, `stopped` or `failed`.
    pub state: String,
    /// Why it failed, when it did.
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub pid: Option<u32>,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub restarts: u32,
    #[serde(default)]
    pub last_exit: Option<i32>,
}

/// The run state of a part of the stack.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunState {
    /// The supervisor's process ID while it runs.
    pub supervisor: Option<u32>,
    /// A detached start's process ID while it runs but has not yet become
    /// the supervisor (`run/start.pid`, written by `start-detached`).
    pub starting: Option<u32>,
    /// Each server, while the supervisor runs.
    pub servers: Vec<ServerState>,
    /// A stop was asked for and the supervisor still runs.
    pub stopping: bool,
    /// The last start in the background ended before its servers ran, or
    /// they all gave up; a clean stop leaves no start behind, and one cut
    /// off (a restart of the computer) leaves its lock.
    pub failed: bool,
}

impl RunState {
    pub fn running(&self) -> bool {
        self.supervisor.is_some()
    }
}

#[derive(Deserialize)]
struct Lock {
    pid: u32,
}

/// Reads a part's run folder. A process ID counts only while that process runs
/// `program` (the command line's file name, such as `haskone-dev.exe`): a
/// file left by a stack that ended is not taken for a running one, even
/// when its ID has gone to another program since.
pub fn read(root: &Path, part: Part, platform: &dyn Platform, program: &str) -> RunState {
    let run = part.run_dir(root);
    let alive = |pid: u32| {
        platform
            .process_path(pid)
            .ok()
            .flatten()
            .is_some_and(|path| {
                path.file_name()
                    .is_some_and(|name| name.eq_ignore_ascii_case(program))
            })
    };
    let supervisor = fs::read_to_string(run.join("supervisor.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<Lock>(&text).ok())
        .map(|lock| lock.pid)
        .filter(|&pid| alive(pid));
    let starting = fs::read_to_string(run.join("start.pid"))
        .ok()
        .and_then(|text| text.trim().parse::<u32>().ok())
        .filter(|&pid| supervisor != Some(pid) && alive(pid));
    let servers = match supervisor {
        Some(_) => servers(&run),
        None => Vec::new(),
    };
    RunState {
        supervisor,
        starting,
        servers,
        stopping: supervisor.is_some() && run.join("stop.request").exists(),
        failed: supervisor.is_none()
            && starting.is_none()
            && run.join("start.pid").exists()
            && !run.join("supervisor.json").exists(),
    }
}

/// The servers in `run/status.json`; none when it is missing or unreadable
/// (it is replaced whole, so a read never sees half a file).
fn servers(run: &Path) -> Vec<ServerState> {
    fs::read_to_string(run.join("status.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use haskone_platform::{Holder, InterruptHandler, ProcessGroup, Protocol, Result};
    use std::path::PathBuf;

    /// A platform where only `pids` run, each as `haskone-dev.exe`.
    struct Running(Vec<u32>);

    impl Platform for Running {
        fn port_holders(&self, _: Protocol, _: u16) -> Result<Vec<Holder>> {
            Ok(Vec::new())
        }
        fn file_lockers(&self, _: &Path) -> Result<Vec<Holder>> {
            Ok(Vec::new())
        }
        fn process_path(&self, pid: u32) -> Result<Option<PathBuf>> {
            Ok(self
                .0
                .contains(&pid)
                .then(|| PathBuf::from(r"C:\stack\haskone-dev.exe")))
        }
        fn prepare(&self, _: &mut std::process::Command) {}
        fn contain(&self, _: &std::process::Child) -> Result<Box<dyn ProcessGroup>> {
            unimplemented!()
        }
        fn on_interrupt(&self, _: InterruptHandler) -> Result<()> {
            Ok(())
        }
        fn hosts_path(&self) -> Result<PathBuf> {
            unimplemented!()
        }
        fn is_elevated(&self) -> bool {
            false
        }
        fn run_elevated(&self, _: &Path, _: &[String]) -> Result<i32> {
            unimplemented!()
        }
        fn is_ca_trusted(&self, _: &[u8]) -> Result<bool> {
            Ok(false)
        }
        fn trust_ca(&self, _: &[u8]) -> Result<()> {
            unimplemented!()
        }
        fn untrust_ca(&self, _: &[u8]) -> Result<()> {
            unimplemented!()
        }
    }

    fn root(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("haskone-run-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("run")).unwrap();
        root
    }

    const STATUS: &str = r#"[
  {"name": "database", "state": "running", "pid": 4732, "port": 13307, "restarts": 0, "lastExit": null, "log": "x"},
  {"name": "php-1", "state": "failed", "reason": "it stopped 5 times", "pid": null, "port": 19200, "restarts": 4, "lastExit": -1073741515, "log": "y"}
]"#;

    #[test]
    fn reads_a_running_stack() {
        let root = root("running");
        fs::write(root.join("run/supervisor.json"), r#"{"pid":100}"#).unwrap();
        fs::write(root.join("run/status.json"), STATUS).unwrap();
        let state = read(&root, Part::Web, &Running(vec![100]), "haskone-dev.exe");
        assert!(state.running());
        assert_eq!(state.servers.len(), 2);
        assert_eq!(state.servers[1].state, "failed");
        assert_eq!(state.servers[1].last_exit, Some(-1073741515));
        assert_eq!(
            state.servers[1].reason.as_deref(),
            Some("it stopped 5 times")
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn each_part_runs_and_stops_on_its_own() {
        let root = root("parts");
        fs::create_dir_all(root.join("run/ai")).unwrap();
        fs::write(root.join("run/ai/supervisor.json"), r#"{"pid":300}"#).unwrap();
        fs::write(root.join("run/ai/stop.request"), "").unwrap();
        let platform = Running(vec![300]);
        let ai = read(&root, Part::Ai, &platform, "haskone-dev.exe");
        assert!(ai.running() && ai.stopping);
        let web = read(&root, Part::Web, &platform, "haskone-dev.exe");
        assert_eq!(web, RunState::default());
        // Its helper is gone and it never took the lock.
        fs::write(root.join("run/start.pid"), "400").unwrap();
        assert!(read(&root, Part::Web, &platform, "haskone-dev.exe").failed);
        assert!(!ai.failed);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn files_of_an_ended_stack_mean_stopped() {
        let root = root("ended");
        fs::write(root.join("run/supervisor.json"), r#"{"pid":100}"#).unwrap();
        fs::write(root.join("run/status.json"), STATUS).unwrap();
        fs::write(root.join("run/start.pid"), "200").unwrap();
        let state = read(&root, Part::Web, &Running(Vec::new()), "haskone-dev.exe");
        assert_eq!(state, RunState::default());
        // A start under way: its helper runs, the supervisor not yet.
        let state = read(&root, Part::Web, &Running(vec![200]), "haskone-dev.exe");
        assert_eq!(state.starting, Some(200));
        assert!(!state.running());
        fs::remove_dir_all(root).unwrap();
    }
}
