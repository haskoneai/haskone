//! Where the stack folder is, for the app and the command line alike.
//!
//! In order: `HASKONE_DEV_ROOT`; a portable stack, the folder named after
//! the product (`haskone`, or `Yankhara` from before the rename) beside the
//! program once it holds a stack (carry both and the stack goes along); the folder the user chose, remembered in `stack-root.txt` in the
//! app's data folder; and the stack an earlier version made in the data
//! folder (`dev`), which keeps working. With none of these the stack has not
//! been placed yet, and `suggest` offers a folder: `haskone` beside a
//! portable copy, else `D:\haskone` when there is a D: drive, else on the
//! system drive.

use std::path::{Path, PathBuf};

use crate::stack::{adopt_earlier_config, has_config};

/// The file in the app's data folder that names the chosen stack folder.
pub const POINTER: &str = "stack-root.txt";
/// The stack folder's name: beside a portable copy, and on a drive.
pub const FOLDER: &str = haskone_brand::product!();
/// The portable folder's name before the product was renamed (2026-12-24):
/// a portable stack made then is still found beside the program.
const EARLIER_FOLDER: &str = "Yankhara";
/// Where versions before the choice kept the stack, in the data folder.
const EARLIER: &str = "dev";
/// The app's identifier before the rename, which named its data folder.
const EARLIER_IDENTIFIER: &str = "dev.yankhara.app";

/// What decides the stack folder, read once by the caller.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    /// `HASKONE_DEV_ROOT`, when set.
    pub env: Option<PathBuf>,
    /// The app's (or the command line's) data folder.
    pub data: Option<PathBuf>,
    /// The folder the program runs from.
    pub program: Option<PathBuf>,
}

impl Places {
    /// The places of this process: the environment, `data` as given, and
    /// the folder of the running program.
    pub fn of_process(data: Option<PathBuf>) -> Self {
        Self {
            // The earlier name still works for scripts written before the
            // rename (2026-12-24).
            env: std::env::var_os("HASKONE_DEV_ROOT")
                .or_else(|| std::env::var_os("YANKHARA_DEV_ROOT"))
                .map(PathBuf::from),
            data,
            program: std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(Path::to_path_buf)),
        }
    }
}

/// Rebuilt from its parts, so `D:/a/b` reads as `D:\a\b`.
fn tidy(path: &Path) -> PathBuf {
    path.components().collect()
}

/// The stack folder, when one is set or found; `None` before the user has
/// placed it.
pub fn chosen(places: &Places) -> Option<PathBuf> {
    let root = find(places)?;
    adopt_earlier_config(&root);
    Some(root)
}

fn find(places: &Places) -> Option<PathBuf> {
    if let Some(env) = places.env.as_deref().filter(|p| !p.as_os_str().is_empty()) {
        return Some(tidy(env));
    }
    if let Some(portable) = portable(places).find(|p| has_config(p)) {
        return Some(portable);
    }
    let data = places.data.as_deref()?;
    // The data folder first, then the one the app had before the rename;
    // a choice made there is carried over on the first read.
    let earlier_data = earlier_data(data);
    for folder in std::iter::once(data).chain(earlier_data.as_deref()) {
        if let Ok(text) = std::fs::read_to_string(folder.join(POINTER)) {
            let line = text.lines().next().unwrap_or("").trim();
            if !line.is_empty() {
                let root = tidy(Path::new(line));
                if folder != data {
                    let _ = remember(places, &root);
                }
                return Some(root);
            }
        }
    }
    std::iter::once(data)
        .chain(earlier_data.as_deref())
        .map(|folder| folder.join(EARLIER))
        .find(|earlier| has_config(earlier))
}

/// The data folder the app had under its identifier before the rename
/// (`dev.yankhara.app…` beside `dev.haskone.app…`), when `data` is named
/// after the current identifier.
fn earlier_data(data: &Path) -> Option<PathBuf> {
    let name = data.file_name()?.to_str()?;
    let rest = name.strip_prefix(haskone_brand::IDENTIFIER)?;
    if haskone_brand::IDENTIFIER == EARLIER_IDENTIFIER {
        return None;
    }
    Some(data.with_file_name(format!("{EARLIER_IDENTIFIER}{rest}")))
}

/// The folders a portable stack may sit in beside the program, the current
/// name first.
fn portable(places: &Places) -> impl Iterator<Item = PathBuf> + '_ {
    let names = if FOLDER == EARLIER_FOLDER {
        &[FOLDER][..]
    } else {
        &[FOLDER, EARLIER_FOLDER][..]
    };
    places
        .program
        .as_deref()
        .into_iter()
        .flat_map(move |program| names.iter().map(move |name| program.join(name)))
}

/// The folder to offer for a stack not placed yet. `drive_d` says whether
/// a D: drive is there; `system` is the system drive's root (`C:\`).
pub fn suggest(places: &Places, portable: bool, drive_d: bool, system: &Path) -> PathBuf {
    if portable && let Some(program) = &places.program {
        return program.join(FOLDER);
    }
    if drive_d {
        PathBuf::from(r"D:\").join(FOLDER)
    } else {
        system.join(FOLDER)
    }
}

/// `suggest` on this machine.
pub fn suggest_here(places: &Places, portable: bool) -> PathBuf {
    let system = std::env::var_os("SystemDrive")
        .map(|d| PathBuf::from(format!("{}\\", d.to_string_lossy())))
        .unwrap_or_else(|| PathBuf::from(r"C:\"));
    // A fixed or removable drive answers at once; only its root is read.
    let drive_d = cfg!(windows) && Path::new(r"D:\").is_dir();
    suggest(places, portable, drive_d, &system)
}

/// Remembers `root` as the stack folder. A portable stack beside the
/// program needs nothing remembered: it is found there wherever it goes.
pub fn remember(places: &Places, root: &Path) -> std::io::Result<()> {
    if portable(places).any(|p| p == root) {
        return Ok(());
    }
    let Some(data) = &places.data else {
        return Err(std::io::Error::other("no data folder"));
    };
    std::fs::create_dir_all(data)?;
    std::fs::write(data.join(POINTER), format!("{}\n", root.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stack::CONFIG_FILE;

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("haskone-location-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_environment_then_a_portable_stack_then_the_choice_then_the_earlier_folder() {
        let base = temp("order");
        let (data, program) = (base.join("data"), base.join("app"));
        std::fs::create_dir_all(&program).unwrap();
        let places = Places {
            env: None,
            data: Some(data.clone()),
            program: Some(program.clone()),
        };
        assert_eq!(chosen(&places), None, "nothing placed yet");

        let earlier = data.join(EARLIER);
        std::fs::create_dir_all(&earlier).unwrap();
        std::fs::write(earlier.join(CONFIG_FILE), "").unwrap();
        assert_eq!(
            chosen(&places),
            Some(earlier.clone()),
            "an earlier stack keeps working"
        );

        let picked = base.join("picked");
        remember(&places, &picked).unwrap();
        assert_eq!(chosen(&places), Some(picked.clone()));

        let portable = program.join(FOLDER);
        std::fs::create_dir_all(&portable).unwrap();
        std::fs::write(portable.join(CONFIG_FILE), "").unwrap();
        assert_eq!(chosen(&places), Some(portable.clone()));
        std::fs::remove_dir_all(&portable).unwrap();

        let before_rename = program.join(EARLIER_FOLDER);
        std::fs::create_dir_all(&before_rename).unwrap();
        std::fs::write(before_rename.join(CONFIG_FILE), "").unwrap();
        assert_eq!(
            chosen(&places),
            Some(before_rename.clone()),
            "a portable stack from before the rename is still found"
        );

        let env = Places {
            env: Some(PathBuf::from("E:/stacks/one")),
            ..places.clone()
        };
        assert_eq!(chosen(&env), Some(PathBuf::from(r"E:\stacks\one")));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_stack_from_before_the_rename_is_found_and_its_settings_adopted() {
        let base = temp("rename");
        let data = base.join(format!("{}.devbuild.abc", haskone_brand::IDENTIFIER));
        let earlier_data = base.join(format!("{EARLIER_IDENTIFIER}.devbuild.abc"));
        let places = Places {
            env: None,
            data: Some(data.clone()),
            program: Some(base.join("app")),
        };
        let stack = base.join("stack");
        std::fs::create_dir_all(&stack).unwrap();
        std::fs::write(stack.join("yankhara.toml"), "[apache]\nport = 8080\n").unwrap();
        std::fs::create_dir_all(&earlier_data).unwrap();
        std::fs::write(earlier_data.join(POINTER), format!("{}\n", stack.display())).unwrap();

        assert_eq!(chosen(&places), Some(stack.clone()));
        assert!(stack.join(CONFIG_FILE).is_file(), "settings file renamed");
        assert!(!stack.join("yankhara.toml").exists());
        assert!(data.join(POINTER).is_file(), "the choice is carried over");

        let older = base.join("older");
        let only_dev = Places {
            data: Some(older.join(format!("{}.devbuild.x", haskone_brand::IDENTIFIER))),
            ..places.clone()
        };
        let dev = older
            .join(format!("{EARLIER_IDENTIFIER}.devbuild.x"))
            .join(EARLIER);
        std::fs::create_dir_all(&dev).unwrap();
        std::fs::write(dev.join("yankhara.toml"), "").unwrap();
        assert_eq!(chosen(&only_dev), Some(dev.clone()));
        assert!(dev.join(CONFIG_FILE).is_file());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_portable_stack_is_not_remembered_and_the_suggestion_follows_the_drives() {
        let base = temp("suggest");
        let places = Places {
            env: None,
            data: Some(base.join("data")),
            program: Some(base.join("app")),
        };
        remember(&places, &base.join("app").join(FOLDER)).unwrap();
        assert!(!base.join("data").join(POINTER).exists());
        let system = Path::new(r"C:\");
        assert_eq!(
            suggest(&places, true, true, system),
            base.join("app").join(FOLDER)
        );
        assert_eq!(
            suggest(&places, false, true, system),
            PathBuf::from(r"D:\").join(FOLDER)
        );
        assert_eq!(
            suggest(&places, false, false, system),
            PathBuf::from(r"C:\").join(FOLDER)
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}
