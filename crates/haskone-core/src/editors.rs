//! The code editors a site can be opened in: haskone Studio (Gui,
//! <https://github.com/brijr/gui>, under haskone's own name) and the usual
//! editors found where their installers put them on Windows, plus any set
//! in `haskone.toml` (`[editors.<id>] exe`, and `name` for one haskone
//! does not know). The command line's `open` and the Localhost page's
//! Open in… button use this list.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// haskone Studio's id. Opening a site in it goes through `gui`, which
/// also says what to set in it for a PHP site.
pub const STUDIO: &str = "studio";
/// The terminal's id: listed last, and never the default.
pub const TERMINAL: &str = "terminal";
/// The id of the product's own code editor, hask Code: VS Code's source under
/// our name, a program of its own.
pub const CODE: &str = "code";
/// The name the Studio is shown by.
pub const STUDIO_NAME: &str = concat!(haskone_brand::product!(), " Studio");

/// `[editors.<id>]` in `haskone.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EditorSettings {
    /// The editor's program; relative paths are from the stack folder.
    pub exe: PathBuf,
    /// The name to show, for an id haskone does not know.
    pub name: String,
}

/// An editor found on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Editor {
    pub id: String,
    pub name: String,
    pub exe: PathBuf,
    /// What goes before the folder on its command line.
    pub args: Vec<String>,
}

/// The folders installers use, as the environment names them.
#[derive(Debug, Clone, Default)]
pub struct Places {
    pub local_app_data: Option<PathBuf>,
    pub program_files: Option<PathBuf>,
    pub program_files_x86: Option<PathBuf>,
}

impl Places {
    /// This machine's (Windows only; elsewhere none, so only editors set in
    /// `haskone.toml` are found).
    pub fn here() -> Self {
        if !cfg!(windows) {
            return Self::default();
        }
        let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
        Self {
            local_app_data: var("LOCALAPPDATA"),
            program_files: var("ProgramFiles"),
            program_files_x86: var("ProgramFiles(x86)"),
        }
    }
}

#[derive(Clone, Copy)]
enum Base {
    LocalAppData,
    ProgramFiles,
    ProgramFilesX86,
}

/// An editor haskone knows: where its installer puts it (a folder name
/// ending in `*` takes the newest such folder, as JetBrains names theirs by
/// version) and what its command line needs before a folder.
struct Known {
    id: &'static str,
    name: &'static str,
    places: &'static [(Base, &'static str)],
    args: &'static [&'static str],
}

const KNOWN: &[Known] = &[
    Known {
        id: CODE,
        name: concat!(haskone_brand::ai_name!(), " Code"),
        places: &[(
            Base::LocalAppData,
            concat!(
                "Programs/",
                haskone_brand::ai_name!(),
                " Code/",
                haskone_brand::ai_name!(),
                " Code.exe"
            ),
        )],
        args: &[],
    },
    Known {
        id: "vscode",
        name: "VS Code",
        places: &[
            (Base::LocalAppData, "Programs/Microsoft VS Code/Code.exe"),
            (Base::ProgramFiles, "Microsoft VS Code/Code.exe"),
        ],
        args: &[],
    },
    Known {
        id: "vscode-insiders",
        name: "VS Code Insiders",
        places: &[
            (
                Base::LocalAppData,
                "Programs/Microsoft VS Code Insiders/Code - Insiders.exe",
            ),
            (
                Base::ProgramFiles,
                "Microsoft VS Code Insiders/Code - Insiders.exe",
            ),
        ],
        args: &[],
    },
    Known {
        id: "cursor",
        name: "Cursor",
        places: &[(Base::LocalAppData, "Programs/cursor/Cursor.exe")],
        args: &[],
    },
    Known {
        id: "windsurf",
        name: "Windsurf",
        places: &[(Base::LocalAppData, "Programs/Windsurf/Windsurf.exe")],
        args: &[],
    },
    Known {
        id: "antigravity",
        name: "Antigravity",
        places: &[
            (
                Base::LocalAppData,
                "Programs/Antigravity IDE/Antigravity IDE.exe",
            ),
            (Base::LocalAppData, "Programs/Antigravity/Antigravity.exe"),
        ],
        args: &[],
    },
    Known {
        id: "kiro",
        name: "Kiro",
        places: &[(Base::LocalAppData, "Programs/Kiro/Kiro.exe")],
        args: &[],
    },
    Known {
        id: "trae",
        name: "Trae",
        places: &[(Base::LocalAppData, "Programs/Trae/Trae.exe")],
        args: &[],
    },
    Known {
        id: "vscodium",
        name: "VSCodium",
        places: &[
            (Base::LocalAppData, "Programs/VSCodium/VSCodium.exe"),
            (Base::ProgramFiles, "VSCodium/VSCodium.exe"),
        ],
        args: &[],
    },
    Known {
        id: "zed",
        name: "Zed",
        places: &[(Base::LocalAppData, "Programs/Zed/Zed.exe")],
        args: &[],
    },
    Known {
        id: "phpstorm",
        name: "PhpStorm",
        places: &[
            (Base::LocalAppData, "Programs/PhpStorm/bin/phpstorm64.exe"),
            (Base::ProgramFiles, "JetBrains/PhpStorm*/bin/phpstorm64.exe"),
        ],
        args: &[],
    },
    Known {
        id: "webstorm",
        name: "WebStorm",
        places: &[
            (Base::LocalAppData, "Programs/WebStorm/bin/webstorm64.exe"),
            (Base::ProgramFiles, "JetBrains/WebStorm*/bin/webstorm64.exe"),
        ],
        args: &[],
    },
    Known {
        id: "sublime",
        name: "Sublime Text",
        places: &[
            (Base::ProgramFiles, "Sublime Text/sublime_text.exe"),
            (Base::ProgramFiles, "Sublime Text 3/sublime_text.exe"),
        ],
        args: &[],
    },
    Known {
        id: "notepadplusplus",
        name: "Notepad++",
        places: &[
            (Base::ProgramFiles, "Notepad++/notepad++.exe"),
            (Base::ProgramFilesX86, "Notepad++/notepad++.exe"),
        ],
        args: &["-openFoldersAsWorkspace"],
    },
];

/// Windows Terminal, opened in the folder.
const TERMINAL_APP: Known = Known {
    id: TERMINAL,
    name: "Windows Terminal",
    places: &[(Base::LocalAppData, "Microsoft/WindowsApps/wt.exe")],
    args: &["-d"],
};

/// The name an editor id is shown by: haskone's for the ones it knows,
/// else the one set in `haskone.toml`, else the id.
pub fn name_of(id: &str, settings: &BTreeMap<String, EditorSettings>) -> String {
    if id == STUDIO {
        return STUDIO_NAME.to_owned();
    }
    if let Some(known) = KNOWN.iter().chain([&TERMINAL_APP]).find(|k| k.id == id) {
        return known.name.to_owned();
    }
    settings
        .get(id)
        .map(|s| s.name.trim())
        .filter(|n| !n.is_empty())
        .map_or_else(|| id.to_owned(), str::to_owned)
}

/// The editors installed: haskone Studio first when `studio` (its program,
/// found by `gui::find`) is given, then the known ones in a fixed order,
/// then the others set in `haskone.toml`, by id, then the terminal. A program set there wins
/// over the usual folder, and one set there that does not exist leaves the
/// editor out.
pub fn installed(
    root: &Path,
    settings: &BTreeMap<String, EditorSettings>,
    studio: Option<PathBuf>,
    places: &Places,
) -> Vec<Editor> {
    let configured = |id: &str| {
        settings
            .get(id)
            .filter(|s| !s.exe.as_os_str().is_empty())
            .map(|s| root.join(&s.exe))
    };
    let mut found = Vec::new();
    if let Some(exe) = studio {
        found.push(Editor {
            id: STUDIO.into(),
            name: STUDIO_NAME.into(),
            exe,
            args: Vec::new(),
        });
    }
    let find = |known: &Known| {
        let exe = match configured(known.id) {
            Some(exe) => exe.is_file().then_some(exe),
            None => known
                .places
                .iter()
                .find_map(|(base, path)| locate(places, *base, path)),
        };
        exe.map(|exe| Editor {
            id: known.id.into(),
            name: known.name.into(),
            exe,
            args: known.args.iter().map(|a| (*a).to_owned()).collect(),
        })
    };
    found.extend(KNOWN.iter().filter_map(find));
    for id in settings.keys() {
        if id == STUDIO || id == TERMINAL || KNOWN.iter().any(|k| k.id == id) {
            continue;
        }
        if let Some(exe) = configured(id).filter(|exe| exe.is_file()) {
            found.push(Editor {
                id: id.clone(),
                name: name_of(id, settings),
                exe,
                args: Vec::new(),
            });
        }
    }
    found.extend(find(&TERMINAL_APP));
    found
}

/// The program at `path` under `base`, when it is there. A component
/// ending in `*` matches the newest folder that starts with the rest.
fn locate(places: &Places, base: Base, path: &str) -> Option<PathBuf> {
    let base = match base {
        Base::LocalAppData => places.local_app_data.as_ref(),
        Base::ProgramFiles => places.program_files.as_ref(),
        Base::ProgramFilesX86 => places.program_files_x86.as_ref(),
    }?;
    let mut at = base.clone();
    for part in path.split('/') {
        match part.strip_suffix('*') {
            Some(prefix) => {
                let mut matches: Vec<PathBuf> = fs::read_dir(&at)
                    .ok()?
                    .filter_map(Result::ok)
                    .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                    .filter(|e| e.file_name().to_string_lossy().starts_with(prefix))
                    .map(|e| e.path())
                    .collect();
                matches.sort_by(|a, b| {
                    crate::catalog::compare_versions(&b.to_string_lossy(), &a.to_string_lossy())
                });
                at = matches.into_iter().next()?;
            }
            None => at.push(part),
        }
    }
    // An app execution alias (Windows Terminal's) cannot be opened as a
    // file, only looked at.
    let there = at.is_file()
        || at.extension().is_some_and(|e| e == "exe")
            && fs::symlink_metadata(&at).is_ok_and(|m| !m.is_dir());
    there.then_some(at)
}

#[cfg(test)]
mod tests {
    use super::{EditorSettings, Places, STUDIO, TERMINAL, installed, name_of};
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};

    fn scratch(name: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/tmp/editors-tests")
            .join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }

    #[test]
    fn finds_editors_where_their_installers_put_them() {
        let dir = scratch("found");
        let local = dir.join("local");
        let programs = dir.join("programs");
        touch(&local.join("Programs/Microsoft VS Code/Code.exe"));
        touch(&programs.join("JetBrains/PhpStorm 2025.2/bin/phpstorm64.exe"));
        touch(&programs.join("JetBrains/PhpStorm 2026.1/bin/phpstorm64.exe"));
        touch(&programs.join("Notepad++/notepad++.exe"));
        touch(&local.join("Microsoft/WindowsApps/wt.exe"));
        let places = Places {
            local_app_data: Some(local),
            program_files: Some(programs.clone()),
            program_files_x86: None,
        };
        let studio = dir.join("Gui.exe");
        let found = installed(&dir, &BTreeMap::new(), Some(studio.clone()), &places);
        let ids: Vec<&str> = found.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(
            ids,
            [STUDIO, "vscode", "phpstorm", "notepadplusplus", TERMINAL]
        );
        assert_eq!(found[4].args, ["-d"]);
        assert_eq!(found[0].exe, studio);
        // The newest PhpStorm folder.
        assert!(
            found[2].exe.to_string_lossy().contains("2026.1"),
            "{:?}",
            found[2].exe
        );
        assert_eq!(found[3].args, ["-openFoldersAsWorkspace"]);
    }

    #[test]
    fn haskone_toml_adds_editors_and_moves_known_ones() {
        let dir = scratch("settings");
        touch(&dir.join("tools/fleet.exe"));
        touch(&dir.join("tools/code.exe"));
        let mut settings = BTreeMap::new();
        settings.insert(
            "fleet".to_owned(),
            EditorSettings {
                exe: "tools/fleet.exe".into(),
                name: "Fleet".into(),
            },
        );
        settings.insert(
            "vscode".to_owned(),
            EditorSettings {
                exe: "tools/code.exe".into(),
                name: String::new(),
            },
        );
        settings.insert(
            "gone".to_owned(),
            EditorSettings {
                exe: "tools/gone.exe".into(),
                name: "Gone".into(),
            },
        );
        let found = installed(&dir, &settings, None, &Places::default());
        let ids: Vec<&str> = found.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ["vscode", "fleet"]);
        assert_eq!(found[0].exe, dir.join("tools/code.exe"));
        assert_eq!(found[1].name, "Fleet");
        assert_eq!(name_of("gone", &settings), "Gone");
        assert_eq!(name_of("other", &settings), "other");
        assert_eq!(name_of("sublime", &settings), "Sublime Text");
    }
}
