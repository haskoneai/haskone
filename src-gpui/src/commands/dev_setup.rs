//! The Localhost page's first run, host side: where the stack goes (the
//! folder `haskone_core::location` offers, or one the user picks), and
//! setting it up there: `haskone-dev setup` in the background, which
//! creates the folder and installs Apache, PHP and MariaDB while the page
//! follows each install, or an import from a Laragon or XAMPP folder found
//! on this machine (`haskone_core::elsewhere`), which reuses its servers.

use std::path::Path;

use haskone_core::elsewhere::{self, Kind};
use haskone_core::location;
use haskone_core::stack::has_config;

use super::dev_stack::{launch, root, run_cli};
use haskone_core::part::Part;

use crate::dev_page::DevFound;
use crate::native_runtime::Host;

/// The other stacks a new one can be set up from.
pub(super) fn found() -> Vec<DevFound> {
    elsewhere::find()
        .into_iter()
        .map(|found| DevFound {
            kind: found.kind.id().to_owned(),
            folder: found.folder.display().to_string(),
        })
        .collect()
}

fn running(root: &Path, part: Part) -> bool {
    let platform = haskone_platform::current();
    haskone_core::run_state::read(root, part, platform.as_ref(), super::dev_stack::CLI).running()
}

/// What the page may ask to set up from: a kind it knows, in a folder that
/// is that kind of stack.
fn source(kind: &str, folder: &str) -> Option<Kind> {
    let kind = match kind {
        "laragon" => Kind::Laragon,
        "xampp" => Kind::Xampp,
        _ => return None,
    };
    elsewhere::is(kind, Path::new(folder)).then_some(kind)
}

/// Sets the stack up in its folder, remembered as the stack folder from
/// now on. Without `from`, `setup` runs in the background; an import runs
/// to its end, so what it refuses (a Laragon database still running) is
/// told.
pub fn dev_stack_setup(host: &Host, from: Option<&DevFound>) -> Result<String, String> {
    let root = root(host)?;
    if running(&root, Part::Web) {
        return Err(argus_core::tr!("stack.setup.stopFirst"));
    }
    let places = crate::dev_cli::places(host);
    location::remember(&places, &root).map_err(|e| e.to_string())?;
    match from {
        None => launch(&root, &["setup"]).map(|()| String::new()),
        Some(found) => {
            let kind = source(&found.kind, &found.folder)
                .ok_or_else(|| argus_core::tr!("app.invalidRequest"))?;
            let command = match kind {
                Kind::Laragon => "import-laragon",
                Kind::Xampp => "import-xampp",
            };
            run_cli(&root, &[command, &found.folder])
        }
    }
}

/// Asks for another stack folder and remembers it; nothing when the picker
/// is cancelled. Not while the stack runs: its servers keep their folder.
/// The folder left behind stays as it is.
pub fn dev_stack_pick_root(host: &Host) -> Result<String, String> {
    let root = root(host)?;
    if running(&root, Part::Web) {
        return Err(argus_core::tr!("stack.setup.stopFirst"));
    }
    if running(&root, Part::Ai) {
        return Err(argus_core::tr!(
            "stack.ai.stopFirst",
            router = haskone_core::catalog::ai_router_name()
        ));
    }
    let Some(folder) = super::pick_path(host, true, None) else {
        return Ok(String::new());
    };
    let folder = Path::new(&folder);
    let places = crate::dev_cli::places(host);
    location::remember(&places, folder).map_err(|e| e.to_string())?;
    Ok(if has_config(folder) {
        String::new()
    } else {
        argus_core::tr!("stack.setup.newFolder")
    })
}

#[cfg(test)]
mod tests {
    use super::source;

    #[test]
    fn sets_up_only_from_a_known_kind_in_a_folder_of_that_kind() {
        let base = std::env::temp_dir().join(format!("haskone-setup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(base.join("laragon.exe"), "").unwrap();
        let folder = base.display().to_string();
        assert!(source("laragon", &folder).is_some());
        assert!(source("xampp", &folder).is_none(), "not an XAMPP folder");
        assert!(source("wamp", &folder).is_none());
        let _ = std::fs::remove_dir_all(&base);
    }
}
