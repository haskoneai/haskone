//! The pause of the stack's AI servers (the router and llama.cpp):
//! a marker in the stack's `data/` folder. While it is there a
//! running stack stops them, a start leaves them out, and the web servers
//! are not touched; removing it starts them again. The marker remembers
//! whether AI access was on in the app, so that resuming brings back what
//! the pause turned off.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const FILE: &str = "ai-paused.json";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Paused {
    /// AI access was on when the pause began.
    pub access: bool,
}

fn marker(data: &Path) -> PathBuf {
    data.join(FILE)
}

/// The pause in force; a marker that does not read still pauses.
pub fn read(data: &Path) -> Option<Paused> {
    let text = fs::read_to_string(marker(data)).ok()?;
    Some(serde_json::from_str(&text).unwrap_or_default())
}

/// Begins a pause. One already in force keeps what it remembers.
pub fn begin(data: &Path, paused: Paused) -> Result<(), String> {
    if read(data).is_some() {
        return Ok(());
    }
    let text = serde_json::to_string(&paused).unwrap_or_default();
    fs::create_dir_all(data)
        .and_then(|()| fs::write(marker(data), text))
        .map_err(|e| format!("cannot write data/{FILE}: {}", e.kind()))
}

/// Ends the pause and returns what it remembered.
pub fn end(data: &Path) -> Result<Paused, String> {
    let paused = read(data).unwrap_or_default();
    match fs::remove_file(marker(data)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("cannot remove data/{FILE}: {}", e.kind()))
        }
        _ => Ok(paused),
    }
}

/// Whether a stack's program is one the pause stops.
pub fn covers(program: &str) -> bool {
    crate::ai_programs::server(program).is_some()
}

#[cfg(test)]
mod tests {
    use super::{Paused, begin, covers, end, read};
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn a_pause_remembers_what_it_turned_off_until_it_ends() {
        let data =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/ai-pause-tests");
        let _ = fs::remove_dir_all(&data);
        assert_eq!(read(&data), None);
        begin(&data, Paused { access: true }).unwrap();
        // Pausing again, with access off by now, forgets nothing.
        begin(&data, Paused { access: false }).unwrap();
        assert_eq!(read(&data), Some(Paused { access: true }));
        assert_eq!(end(&data), Ok(Paused { access: true }));
        assert_eq!(read(&data), None);
        assert_eq!(end(&data), Ok(Paused { access: false }));
        let _ = fs::remove_dir_all(&data);
    }

    #[test]
    fn only_the_ai_servers_are_paused() {
        assert!(covers(crate::freellmapi::PROGRAM));
        assert!(covers(crate::llamacpp::PROGRAM));
        assert!(!covers("apache") && !covers("database"));
    }
}
