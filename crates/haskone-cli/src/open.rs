//! `editors` lists the code editors found (`haskone_core::editors`), and
//! `open <site> [--in <editor>]` opens a site's folder in one: the first
//! found unless one is named. haskone Studio goes through `studio`, which
//! also says what to set in it for a PHP site.

use haskone_core::CLI;
use haskone_core::stack::CONFIG_FILE;
use std::path::Path;
use std::process::{Command, Stdio};

use haskone_core::editors::{self, STUDIO};

use crate::{gui, load};

pub fn list(root: &Path) -> Result<(), String> {
    let stack = load(root)?;
    let found = stack.editors();
    if found.is_empty() {
        println!(
            "No code editor found. Set one in {CONFIG_FILE}: [editors.<id>] exe = \"...\" and name."
        );
    }
    for editor in found {
        println!(
            "{:<16} {:<16} {}",
            editor.id,
            editor.name,
            editor.exe.display()
        );
    }
    Ok(())
}

pub fn open(root: &Path, args: &[String]) -> Result<(), String> {
    let mut args = args.to_vec();
    let wanted = match args.iter().position(|a| a == "--in") {
        Some(at) if at + 1 < args.len() => {
            let id = args.remove(at + 1);
            args.remove(at);
            Some(id)
        }
        Some(_) => {
            return Err(concat!(
                "--in needs an editor, such as vscode (see ",
                haskone_brand::cli!(),
                " editors)"
            )
            .into());
        }
        None => None,
    };
    let name = args.first().ok_or(concat!(
        "Usage: ",
        haskone_brand::cli!(),
        " open <site> [--in <editor>]"
    ))?;
    let stack = load(root)?;
    let found = stack.editors();
    let editor = match &wanted {
        Some(id) => found
            .iter()
            .find(|e| e.id.eq_ignore_ascii_case(id))
            .ok_or_else(|| {
                format!(
                    "{} is not installed, or not where {CONFIG_FILE} says. See {CLI} editors.",
                    editors::name_of(id, &stack.config.editors)
                )
            })?,
        None => found
            .iter()
            .find(|e| e.id != editors::TERMINAL)
            .ok_or(concat!(
                "No code editor found. See ",
                haskone_brand::cli!(),
                " editors."
            ))?,
    };
    if editor.id == STUDIO {
        return gui::open(root, Some(name));
    }
    let (sites, _) = stack.sites();
    let site = sites
        .into_iter()
        .find(|s| s.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| format!("There is no site {name} in {}.", stack.www().display()))?;
    Command::new(&editor.exe)
        .args(&editor.args)
        .arg(&site.folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot start {}: {e}", editor.exe.display()))?;
    println!("Opened {} in {}.", site.folder.display(), editor.name);
    Ok(())
}
