//! Installing haskone Studio on request, for an app that does not ship it:
//! the brand's website lists the current build in `studio/latest.json`, and
//! the build is unpacked into the folder `gui::usual_places` looks in
//! (`%LOCALAPPDATA%\Programs\<product> Studio`), so every way of opening a
//! site in the Studio finds it.
//!
//! The list names, per system (`install::target`), an archive and its
//! SHA-256, in the version catalog's form (`catalog::Download`). The archive
//! is checked before it is unpacked, unpacked beside the folder, and only
//! then moved into place, so a failed install leaves the one before it.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::catalog::Download;
use crate::editors::STUDIO_NAME;
use crate::install::{self, Fetch};

/// Where the list is, under the brand's website.
pub const MANIFEST_PATH: &str = "/studio/latest.json";

/// The file in the install folder that says which version it holds.
const VERSION_FILE: &str = ".studio-version";

/// `studio/latest.json`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub version: String,
    /// By `install::target()`: `windows-x64`, `macos-arm64`, ...
    pub downloads: BTreeMap<String, Download>,
}

/// The list's address, when the brand has a website.
pub fn manifest_url() -> Option<String> {
    haskone_brand::HOMEPAGE.map(|home| format!("{}{MANIFEST_PATH}", home.trim_end_matches('/')))
}

/// Reads and checks a list: HTTPS addresses only, and a SHA-256 for each.
pub fn parse(text: &str) -> Result<Manifest, String> {
    let manifest: Manifest =
        serde_json::from_str(text).map_err(|e| format!("the Studio list is not valid: {e}"))?;
    if manifest.version.trim().is_empty() {
        return Err("the Studio list names no version".into());
    }
    for (target, download) in &manifest.downloads {
        if download.urls().any(|url| !url.starts_with("https://")) {
            return Err(format!(
                "the Studio download for {target} is not an https:// address"
            ));
        }
        let hex = download.sha256.len() == 64
            && download
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !hex {
            return Err(format!(
                "the Studio download for {target} has no valid SHA-256"
            ));
        }
        if download.root(STUDIO_NAME).is_none() {
            return Err(format!(
                "the Studio download for {target} does not lead to {STUDIO_NAME}"
            ));
        }
    }
    Ok(manifest)
}

/// The program's file name on this system.
pub fn program_name() -> String {
    format!("{STUDIO_NAME}{}", std::env::consts::EXE_SUFFIX)
}

/// The install folder under the local application data folder.
pub fn folder(local_app_data: &Path) -> PathBuf {
    local_app_data.join("Programs").join(STUDIO_NAME)
}

/// The version an install made here holds; none when the folder was not
/// made by [`install`] (or holds no Studio).
pub fn installed_version(local_app_data: &Path) -> Option<String> {
    let folder = folder(local_app_data);
    if !folder.join(program_name()).is_file() {
        return None;
    }
    let text = fs::read_to_string(folder.join(VERSION_FILE)).ok()?;
    Some(text.trim().to_owned()).filter(|v| !v.is_empty())
}

/// Downloads this system's build from `manifest` (into `downloads`, where a
/// checked copy is reused), and puts it in [`folder`], replacing the one
/// there. Returns the program's path.
pub fn install(
    manifest: &Manifest,
    local_app_data: &Path,
    downloads: &Path,
    fetch: &dyn Fetch,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<PathBuf, String> {
    let target = install::target();
    let download = manifest
        .downloads
        .get(&target)
        .ok_or_else(|| format!("{STUDIO_NAME} has no download for {target} yet"))?;
    let root = download
        .root(STUDIO_NAME)
        .ok_or_else(|| format!("the Studio download for {target} is not valid"))?;
    let archive = install::obtain(downloads, download, fetch, progress)?;
    let dest = folder(local_app_data);
    let parent = dest
        .parent()
        .ok_or("the install folder has no parent")?
        .to_path_buf();
    let partial = parent.join(format!(".{STUDIO_NAME}.partial"));
    let old = parent.join(format!(".{STUDIO_NAME}.old"));
    let _ = fs::remove_dir_all(&partial);
    let _ = fs::remove_dir_all(&old);
    fs::create_dir_all(&partial)
        .map_err(|e| format!("cannot create {}: {e}", partial.display()))?;
    let placed = install::unpack(&archive, &root, &partial).and_then(|()| {
        if partial.join(program_name()).is_file() {
            fs::write(partial.join(VERSION_FILE), &manifest.version)
                .map_err(|e| format!("cannot write the version: {e}"))
        } else {
            Err(format!("the download has no {}", program_name()))
        }
    });
    if let Err(e) = placed {
        let _ = fs::remove_dir_all(&partial);
        return Err(e);
    }
    // The one there steps aside first, so a failed move can put it back.
    if dest.exists() {
        fs::rename(&dest, &old).map_err(|_| {
            let _ = fs::remove_dir_all(&partial);
            format!("{STUDIO_NAME} could not be replaced. Close it and try again.")
        })?;
    }
    if let Err(e) = fs::rename(&partial, &dest) {
        let _ = fs::rename(&old, &dest);
        let _ = fs::remove_dir_all(&partial);
        return Err(format!("cannot move {STUDIO_NAME} into place: {e}"));
    }
    let _ = fs::remove_dir_all(&old);
    Ok(dest.join(program_name()))
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use sha2::{Digest, Sha256};
    use zip::write::SimpleFileOptions;

    use super::{Fetch, Manifest, folder, install, installed_version, parse, program_name};

    struct Serve(Vec<u8>);

    impl Fetch for Serve {
        fn fetch(
            &self,
            _: &str,
            to: &mut dyn Write,
            _: &mut dyn FnMut(u64, Option<u64>),
        ) -> Result<(), String> {
            to.write_all(&self.0).map_err(|e| e.to_string())
        }
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("haskone-studio-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A build as the Studio's packaging leaves it: a top folder with the
    /// program and its resources.
    fn build(marker: &[u8]) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        let mut zip = zip::ZipWriter::new(&mut bytes);
        for (name, data) in [
            (format!("studio/{}", program_name()), marker),
            ("studio/resources/app.asar".to_owned(), b"app".as_slice()),
        ] {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap();
        bytes.into_inner()
    }

    fn manifest(version: &str, archive: &[u8]) -> Manifest {
        let sha: String = Sha256::digest(archive)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let text = serde_json::json!({
            "version": version,
            "downloads": {
                crate::install::target(): {
                    "url": format!("https://example.com/studio-{version}.zip"),
                    "sha256": sha,
                    "entry": format!("studio/{}", program_name()),
                }
            }
        });
        parse(&text.to_string()).unwrap()
    }

    #[test]
    fn installs_and_replaces_a_build() {
        let dir = scratch("replace");
        let (data, downloads) = (dir.join("local"), dir.join("downloads"));
        let first = build(b"one");
        let exe = install(
            &manifest("1.0.0", &first),
            &data,
            &downloads,
            &Serve(first),
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(exe, folder(&data).join(program_name()));
        assert_eq!(std::fs::read(&exe).unwrap(), b"one");
        assert!(folder(&data).join("resources/app.asar").is_file());
        assert_eq!(installed_version(&data).as_deref(), Some("1.0.0"));

        let second = build(b"two");
        install(
            &manifest("1.1.0", &second),
            &data,
            &downloads,
            &Serve(second),
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"two");
        assert_eq!(installed_version(&data).as_deref(), Some("1.1.0"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn keeps_the_build_there_when_a_download_is_wrong() {
        let dir = scratch("wrong");
        let (data, downloads) = (dir.join("local"), dir.join("downloads"));
        let good = build(b"good");
        install(
            &manifest("1.0.0", &good),
            &data,
            &downloads,
            &Serve(good),
            &mut |_, _| {},
        )
        .unwrap();
        // The list promises one file; another arrives.
        let promised = build(b"promised");
        let error = install(
            &manifest("2.0.0", &promised),
            &data,
            &downloads,
            &Serve(build(b"tampered")),
            &mut |_, _| {},
        )
        .unwrap_err();
        assert!(error.contains("SHA-256"));
        assert_eq!(
            std::fs::read(folder(&data).join(program_name())).unwrap(),
            b"good"
        );
        assert_eq!(installed_version(&data).as_deref(), Some("1.0.0"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn refuses_lists_that_are_not_safe_to_follow() {
        let entry = |url: &str, sha: &str, at: &str| {
            serde_json::json!({ "version": "1", "downloads": { "windows-x64": { "url": url, "sha256": sha, "entry": at } } })
                .to_string()
        };
        let sha = "a".repeat(64);
        let exe = format!("{}.exe", super::STUDIO_NAME);
        assert!(parse(&entry("https://example.com/s.zip", &sha, &exe)).is_ok());
        assert!(parse(&entry("http://example.com/s.zip", &sha, &exe)).is_err());
        assert!(parse(&entry("https://example.com/s.zip", "abc", &exe)).is_err());
        assert!(parse(&entry("https://example.com/s.zip", &"A".repeat(64), &exe)).is_err());
        assert!(parse(&entry("https://example.com/s.zip", &sha, "other.exe")).is_err());
        assert!(parse(r#"{"version":"","downloads":{}}"#).is_err());
        assert!(parse(r#"{"version":"1","downloads":{},"extra":1}"#).is_err());
    }

    #[test]
    fn the_list_is_on_the_brands_website() {
        if let Some(url) = super::manifest_url() {
            assert!(url.starts_with("https://") && url.ends_with(super::MANIFEST_PATH));
        }
    }
}
