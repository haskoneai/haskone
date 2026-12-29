//! The code editors' own icons, read once from each editor's program on a
//! background thread (`commands::dev_stack` names the programs) and kept by
//! editor id for the Open in… button and its menu. An editor installed or
//! moved meanwhile is read again.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

struct Kept {
    exe: PathBuf,
    /// None while it is being read, or when the program has none.
    png: Option<Arc<[u8]>>,
}

static ICONS: Mutex<Option<HashMap<String, Kept>>> = Mutex::new(None);

/// Reads the icons of `programs` (id and program) not read yet, in the
/// background.
pub fn read(programs: impl Iterator<Item = (String, PathBuf)>) {
    let mut icons = ICONS.lock().unwrap_or_else(|e| e.into_inner());
    let icons = icons.get_or_insert_default();
    let new: Vec<(String, PathBuf)> = programs
        .filter(|(id, exe)| icons.get(id).is_none_or(|kept| kept.exe != *exe))
        .collect();
    if new.is_empty() {
        return;
    }
    for (id, exe) in &new {
        icons.insert(
            id.clone(),
            Kept {
                exe: exe.clone(),
                png: None,
            },
        );
    }
    let _ = std::thread::Builder::new()
        .name("editor-icons".into())
        .spawn(move || {
            for (id, exe) in new {
                let png = extract(&exe);
                let mut icons = ICONS.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(kept) = icons.as_mut().and_then(|i| i.get_mut(&id)) {
                    kept.png = png.map(Into::into);
                }
            }
        });
}

#[cfg(windows)]
fn extract(exe: &std::path::Path) -> Option<Vec<u8>> {
    argus_core::meta::program_icon(exe)
}

#[cfg(not(windows))]
fn extract(_: &std::path::Path) -> Option<Vec<u8>> {
    None
}

/// An editor's icon as a PNG, once read.
pub fn png(id: &str) -> Option<Arc<[u8]>> {
    ICONS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()?
        .get(id)?
        .png
        .clone()
}
