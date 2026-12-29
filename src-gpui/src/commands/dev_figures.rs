//! The Localhost page's figures that come from files
//! (`haskone_core::figures`), read on a thread of its own while the page
//! polls; each poll returns the last result.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use argus_app::automation::format::{local_offset, now_ms};
use haskone_core::figures::Reader;
use haskone_core::stack::Stack;

use crate::dev_page::DevFigures;

/// How long the requests of a look stand.
const FRESH: Duration = Duration::from_secs(5);

struct Looks {
    root: PathBuf,
    last: Option<DevFigures>,
    started: Option<Instant>,
    /// None while a look has it.
    reader: Option<Reader>,
}

static LOOKS: Mutex<Option<Looks>> = Mutex::new(None);

/// The last look's figures of the stack at `root`, none before the first
/// has finished; starts another in the background when it is stale.
pub(super) fn look(root: &Path) -> Option<DevFigures> {
    let mut held = LOOKS.lock().unwrap_or_else(|e| e.into_inner());
    if held.as_ref().is_none_or(|looks| looks.root != root) {
        *held = Some(Looks {
            root: root.to_owned(),
            last: None,
            started: None,
            reader: Some(Reader::default()),
        });
    }
    let looks = held.as_mut()?;
    if looks.started.is_none_or(|at| at.elapsed() >= FRESH)
        && let Some(mut reader) = looks.reader.take()
    {
        looks.started = Some(Instant::now());
        let root = root.to_owned();
        let spawned = std::thread::Builder::new()
            .name("stack-figures".into())
            .spawn(move || {
                let figures = read(&root, &mut reader);
                let mut held = LOOKS.lock().unwrap_or_else(|e| e.into_inner());
                // The folder may have been changed meanwhile.
                if let Some(looks) = held.as_mut().filter(|looks| looks.root == root) {
                    looks.last = figures.or(looks.last.take());
                    looks.reader = Some(reader);
                }
            });
        if spawned.is_err() {
            looks.reader = Some(Reader::default());
        }
    }
    looks.last.clone()
}

fn read(root: &Path, reader: &mut Reader) -> Option<DevFigures> {
    let stack = Stack::load(root).ok()?;
    let now = now_ms();
    Some(reader.look(&stack, now, local_offset(now)))
}
