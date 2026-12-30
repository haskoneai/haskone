//! The landing page's live figures: while the stack runs, `start` writes
//! `etc/landing/status.json` every few seconds, each server's state with its
//! processor use (percent of the whole machine, from the change in its
//! processor time) and memory. The page reads it from
//! `/_haskone/status.json` (`haskone_core::landing`). One thread
//! looks every 10 seconds for AI gateways on this computer
//! (`haskone_core::ai`), another reads the figures that come from files
//! (`haskone_core::figures`) and whether the local domain works, so a slow
//! look never holds up the servers' own.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use haskone_core::ai::{self, Gateway};
use haskone_core::figures::{Figures, Reader};
use haskone_core::stack::Stack;

use haskone_core::supervisor::Status;

pub struct Live {
    file: PathBuf,
    cpus: f64,
    /// Each server's processor time at the last write, and when.
    last: HashMap<String, (u64, Instant)>,
    /// The AI gateways the thread found last; none before its first look.
    gateways: Arc<Mutex<Option<Vec<Gateway>>>>,
    /// What the other thread read last.
    files: Arc<Mutex<Option<Files>>>,
}

/// What comes from files, as the page takes it.
#[derive(Clone, serde::Serialize)]
struct Files {
    figures: Figures,
    /// How the projects' local-domain names open: `https`, or `http` while
    /// browsers would warn about the certificate, or null while the hosts
    /// file lacks them.
    domain: Option<&'static str>,
}

/// How often the AI gateways are looked for.
const AI_EVERY: Duration = Duration::from_secs(10);
/// How often the files are read.
const FILES_EVERY: Duration = Duration::from_secs(5);

impl Live {
    pub fn new(root: &Path, landing: &Path) -> Self {
        let cpus = std::thread::available_parallelism().map_or(1, usize::from);
        let gateways = Arc::new(Mutex::new(None));
        // The thread ends with the process: `start` exits when the stack stops.
        let found = Arc::clone(&gateways);
        let _ = std::thread::Builder::new()
            .name("ai-gateways".into())
            .spawn(move || {
                loop {
                    let list = ai::find(&ai::ask);
                    if let Ok(mut slot) = found.lock() {
                        *slot = Some(list);
                    }
                    std::thread::sleep(AI_EVERY);
                }
            });
        let files = Arc::new(Mutex::new(None));
        let (read, root) = (Arc::clone(&files), root.to_owned());
        let _ = std::thread::Builder::new()
            .name("stack-files".into())
            .spawn(move || {
                let mut reader = Reader::default();
                loop {
                    if let Ok(stack) = crate::load(&root) {
                        let (now, offset) = local_now();
                        let look = Files {
                            figures: reader.look(&stack, now, offset),
                            domain: domain(&stack),
                        };
                        if let Ok(mut slot) = read.lock() {
                            *slot = Some(look);
                        }
                    }
                    std::thread::sleep(FILES_EVERY);
                }
            });
        Self {
            file: landing.join("status.json"),
            cpus: cpus as f64,
            last: HashMap::new(),
            gateways,
            files,
        }
    }

    /// `projects`: the project folders' names, which the page compares with
    /// the ones it shows and reloads on a change.
    pub fn write(&mut self, statuses: &[Status], projects: &[String]) {
        let Some(folder) = self.file.parent() else {
            return;
        };
        // The landing folder exists once a start has written the page.
        if !folder.is_dir() {
            return;
        }
        let now = Instant::now();
        let servers: Vec<serde_json::Value> = statuses
            .iter()
            .map(|status| {
                let cpu = status.cpu_ms.and_then(|ms| {
                    let before = self.last.insert(status.name.clone(), (ms, now));
                    let (then_ms, then) = before?;
                    let wall = now.duration_since(then).as_secs_f64() * 1000.0;
                    (wall > 0.0 && ms >= then_ms)
                        .then(|| ((ms - then_ms) as f64 / wall / self.cpus * 100.0).min(100.0))
                });
                let mut value = serde_json::to_value(status).unwrap_or_default();
                if let Some(map) = value.as_object_mut() {
                    // Paths stay out of a page served to the browser.
                    map.remove("log");
                    map.insert(
                        "cpu".into(),
                        cpu.map_or(serde_json::Value::Null, Into::into),
                    );
                }
                value
            })
            .collect();
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        // Null until the first look, so the page can say it is still looking.
        let gateways = self
            .gateways
            .lock()
            .ok()
            .and_then(|slot| slot.clone())
            .map_or(serde_json::Value::Null, |list| {
                serde_json::to_value(list).unwrap_or_default()
            });
        let files = self.files.lock().ok().and_then(|slot| slot.clone());
        let text = serde_json::json!({
            "time": time,
            "servers": servers,
            "ai": gateways,
            "projects": projects,
            "edition": haskone_core::landing::edition(),
            "files": files,
        })
        .to_string();
        let temporary = self.file.with_extension("json.tmp");
        if fs::write(&temporary, text).is_ok() {
            let _ = fs::rename(temporary, &self.file);
        }
    }

    /// The stack stopped: no figures to show.
    pub fn clear(&self) {
        let _ = fs::remove_file(&self.file);
    }
}

/// Now in milliseconds since 1970, and the local time's seconds east of UTC.
fn local_now() -> (i64, i32) {
    let now = time::OffsetDateTime::now_utc();
    let offset = time::UtcOffset::local_offset_at(now).map_or(0, time::UtcOffset::whole_seconds);
    ((now.unix_timestamp_nanos() / 1_000_000) as i64, offset)
}

/// See `Files::domain`.
fn domain(stack: &Stack) -> Option<&'static str> {
    let (sites, _) = stack.sites();
    let names: Vec<String> = sites
        .iter()
        .flat_map(|site| site.host_names(stack.domain()))
        .collect();
    let text = fs::read_to_string(crate::PLATFORM.hosts_path().ok()?).ok()?;
    let listed = haskone_core::hosts::listed(&text, &stack.owner);
    if names.is_empty() || !names.iter().all(|name| listed.contains(name)) {
        return None;
    }
    let secure = stack.web_ports()?.1.is_some()
        && haskone_core::certs::Authority::existing(&stack.path("ssl"), stack.domain())
            .is_some_and(|der| crate::PLATFORM.is_ca_trusted(&der).unwrap_or(false));
    Some(if secure { "https" } else { "http" })
}
