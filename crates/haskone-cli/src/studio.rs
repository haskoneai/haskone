//! `install studio [--open <site>]`: downloads the Studio's current build
//! from the brand's website (`haskone_core::studio_install`), then opens the
//! site asked for. The Localhost page's Studio button runs it and follows its
//! progress file, as it follows the servers' installs (`versions`).

use std::path::Path;
use std::time::{Duration, Instant};

use haskone_core::editors::{Places, STUDIO, STUDIO_NAME};
use haskone_core::install::Fetch;
use haskone_core::studio_install::{self, Manifest};
use haskone_core::versions::{self, Progress};

use crate::gui;
use crate::versions::{Http, failed};

/// The site after `--open`, when there is one.
fn site_to_open<'a>(args: &[&'a str]) -> Result<Option<&'a str>, String> {
    match args {
        [] => Ok(None),
        ["--open", site] => Ok(Some(site)),
        _ => Err(concat!(
            "Usage: ",
            haskone_brand::cli!(),
            " install studio [--open <site>]"
        )
        .into()),
    }
}

fn manifest(http: &Http) -> Result<Manifest, String> {
    let url =
        studio_install::manifest_url().ok_or("this build has no website to download it from")?;
    let mut text = Vec::new();
    http.fetch(&url, &mut text, &mut |_, _| {})
        .map_err(|_| "it is not available to download right now".to_owned())?;
    studio_install::parse(&String::from_utf8_lossy(&text))
}

pub fn install(root: &Path, args: &[&str]) -> Result<(), String> {
    let site = site_to_open(args)?;
    println!("Installing {STUDIO_NAME}");
    let mut progress = Progress {
        pid: std::process::id(),
        version: String::new(),
        done: 0,
        total: None,
        error: None,
    };
    let _ = versions::write_progress(root, STUDIO, &progress);
    let local = Places::here().local_app_data;
    let placed = Http::new().and_then(|http| {
        let local = local.ok_or("it can only be downloaded on Windows for now")?;
        let manifest = manifest(&http)?;
        progress.version.clone_from(&manifest.version);
        let mut last = Instant::now() - Duration::from_secs(1);
        studio_install::install(
            &manifest,
            &local,
            &root.join("downloads"),
            &http,
            &mut |done, total| {
                // The end too: the page then says that it unpacks.
                if last.elapsed() < Duration::from_millis(500) && Some(done) != total {
                    return;
                }
                last = Instant::now();
                progress.done = done;
                progress.total = total;
                let _ = versions::write_progress(root, STUDIO, &progress);
            },
        )
    });
    let exe = placed.map_err(|e| failed(root, STUDIO, &mut progress, e))?;
    println!("Checked (SHA-256) and installed in {}.", exe.display());
    let opened = site.map_or(Ok(()), |site| gui::open(root, Some(site)));
    versions::clear_progress(root, STUDIO);
    opened
}

#[cfg(test)]
mod tests {
    use super::site_to_open;

    #[test]
    fn takes_only_a_site_to_open() {
        assert_eq!(site_to_open(&[]), Ok(None));
        assert_eq!(site_to_open(&["--open", "shop"]), Ok(Some("shop")));
        assert!(site_to_open(&["--open"]).is_err());
        assert!(site_to_open(&["1.0"]).is_err());
    }
}
