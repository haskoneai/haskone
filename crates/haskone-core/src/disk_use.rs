//! How much room the stack takes: its databases, and everything it
//! installed and keeps (`bin`, `data`, `logs`, …). The projects are the
//! user's own and are left out, as they can hold any number of files.

use std::path::Path;

use crate::stack::Stack;

/// Bytes on disk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiskUse {
    /// None while no database server is installed.
    pub database: Option<u64>,
    /// The stack folder without the projects.
    pub stack: u64,
}

/// Adds up the files; takes seconds for a large folder, so call it on a
/// thread of its own.
pub fn measure(stack: &Stack) -> DiskUse {
    let www = stack.www();
    let database = stack.database_folder();
    DiskUse {
        database: database.as_deref().map(|folder| size(folder, None)),
        stack: size(&stack.root, Some(&www))
            // A data folder set elsewhere is the stack's too.
            + database
                .filter(|folder| !folder.starts_with(&stack.root))
                .map_or(0, |folder| size(&folder, None)),
    }
}

/// The files under `folder`, without those under `skip`. Links are not
/// followed: what they lead to is counted where it lies.
fn size(folder: &Path, skip: Option<&Path>) -> u64 {
    let mut total = 0;
    let mut waiting = vec![folder.to_owned()];
    while let Some(folder) = waiting.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.is_dir() {
                let path = entry.path();
                if skip != Some(path.as_path()) {
                    waiting.push(path);
                }
            } else if meta.is_file() {
                total += meta.len();
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::size;

    #[test]
    fn adds_up_the_files_outside_the_projects() {
        let root = std::env::temp_dir().join(format!("haskone-disk-use-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let file = |path: &str, bytes: usize| {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, vec![0; bytes]).unwrap();
        };
        file("haskone.toml", 1);
        file("data/mariadb/shop/orders.ibd", 10);
        file("www/shop/index.php", 100);
        assert_eq!(size(&root, Some(&root.join("www"))), 11);
        assert_eq!(size(&root.join("data/mariadb"), None), 10);
        assert_eq!(size(&root.join("none"), None), 0);
        let _ = std::fs::remove_dir_all(&root);
    }
}
