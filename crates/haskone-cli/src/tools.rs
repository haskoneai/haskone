//! `composer`: Composer run with the stack's own PHP and `php.ini`, in the
//! current folder, so a project needs no PHP on PATH.

use std::path::Path;
use std::process::{Command, ExitCode};

use haskone_core::tools;

use crate::load;

pub fn composer(root: &Path, args: &[String]) -> ExitCode {
    match run(root, args) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run(root: &Path, args: &[String]) -> Result<ExitCode, String> {
    let stack = load(root)?;
    let phar = tools::composer(&stack.path("bin")).ok_or(concat!(
        "Composer is not installed: run `",
        haskone_brand::cli!(),
        " install composer`, or Install on the Localhost page."
    ))?;
    let (php, ini) = stack.php_cli().map_err(|p| p.to_string())?;
    let status = Command::new(&php)
        .arg("-c")
        .arg(&ini)
        .arg(&phar)
        .args(args)
        .status()
        .map_err(|e| format!("cannot run {}: {e}", php.display()))?;
    // Composer's own exit code, for scripts that check it.
    Ok(status
        .code()
        .and_then(|c| u8::try_from(c).ok())
        .map_or(ExitCode::FAILURE, ExitCode::from))
}
