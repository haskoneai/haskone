//! Other local stacks on this machine that a new stack can be set up from:
//! Laragon and XAMPP in their usual folders. Only a few files are looked
//! at; nothing is read inside them here.

use std::path::{Path, PathBuf};

/// A kind of local stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Laragon,
    Xampp,
}

impl Kind {
    /// The name the command line and the app use.
    pub fn id(self) -> &'static str {
        match self {
            Self::Laragon => "laragon",
            Self::Xampp => "xampp",
        }
    }

    /// The file that marks a folder as this stack.
    fn marker(self) -> &'static str {
        match self {
            Self::Laragon => "laragon.exe",
            Self::Xampp => "xampp-control.exe",
        }
    }
}

/// A stack found: what it is and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub kind: Kind,
    pub folder: PathBuf,
}

/// Whether `folder` is a stack of `kind`.
pub fn is(kind: Kind, folder: &Path) -> bool {
    folder.join(kind.marker()).is_file()
}

/// The stacks in `\laragon` and `\xampp` on the given drive roots, in
/// that order.
pub fn find_on(roots: &[PathBuf]) -> Vec<Found> {
    let mut found = Vec::new();
    for (kind, name) in [(Kind::Laragon, "laragon"), (Kind::Xampp, "xampp")] {
        for root in roots {
            let folder = root.join(name);
            if is(kind, &folder) {
                found.push(Found { kind, folder });
            }
        }
    }
    found
}

/// `find_on` the system drive and D:.
pub fn find() -> Vec<Found> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let system = std::env::var_os("SystemDrive")
        .map(|d| format!("{}\\", d.to_string_lossy()))
        .unwrap_or_else(|| r"C:\".to_owned());
    let mut roots = vec![PathBuf::from(&system)];
    if !system.eq_ignore_ascii_case(r"D:\") {
        roots.push(PathBuf::from(r"D:\"));
    }
    find_on(&roots)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_laragon_and_xampp_by_their_programs() {
        let base = std::env::temp_dir().join(format!("haskone-elsewhere-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (c, d) = (base.join("c"), base.join("d"));
        std::fs::create_dir_all(d.join("laragon")).unwrap();
        std::fs::write(d.join("laragon").join("laragon.exe"), "").unwrap();
        std::fs::create_dir_all(c.join("xampp")).unwrap();
        std::fs::write(c.join("xampp").join("xampp-control.exe"), "").unwrap();
        // A folder without its program is not one.
        std::fs::create_dir_all(c.join("laragon")).unwrap();
        let found = find_on(&[c.clone(), d.clone()]);
        assert_eq!(
            found,
            vec![
                Found {
                    kind: Kind::Laragon,
                    folder: d.join("laragon")
                },
                Found {
                    kind: Kind::Xampp,
                    folder: c.join("xampp")
                },
            ]
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}
