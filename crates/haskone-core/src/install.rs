//! Installing catalog versions into `bin/<folder>/<id>-<version>/`
//! (docs/project/phase-1-plan.md, section 5).
//!
//! An archive is downloaded to `downloads/`, checked against the catalog's
//! SHA-256 and only then unpacked, into a hidden folder beside the target
//! that is renamed into place once the program is found in it. A failed or
//! interrupted install leaves no half-made version for the stack to pick up.
//! Downloading itself is the caller's ([`Fetch`]), so this module stays free
//! of network code.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::catalog::{self, Download, Service, Version};

/// Unpacked archives larger than this are refused (a ZIP bomb, or a wrong file).
const MAX_UNPACKED: u64 = 4 << 30;

/// Downloads a file. `progress` gets the bytes so far and the total when known.
pub trait Fetch {
    fn fetch(
        &self,
        url: &str,
        to: &mut dyn Write,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<(), String>;
}

/// The catalog's name for this system's downloads: `windows-x64`, `linux-arm64`, ...
pub fn target() -> String {
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    format!("{}-{arch}", std::env::consts::OS)
}

/// A version found in `bin/<folder>/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    /// The folder name, such as `php-8.4.29` or `httpd-2.4.66-260223-Win64-VS18`.
    pub name: String,
    pub path: PathBuf,
    /// The catalog version this folder is (`<id>-<version>`), when it is one.
    pub version: Option<String>,
}

/// The versions in `bin/<folder>/`, newest first. Hidden folders (an install
/// in progress) are left out.
pub fn installed(bin: &Path, service: &Service) -> Vec<Installed> {
    let dir = bin.join(service.folder());
    let mut found: Vec<Installed> = fs::read_dir(&dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|name| !name.starts_with('.'))
                .map(|name| Installed {
                    version: name
                        .strip_prefix(&format!("{}-", service.id))
                        .filter(|v| service.versions.iter().any(|known| known.version == *v))
                        .map(str::to_owned),
                    path: dir.join(&name),
                    name,
                })
                .collect()
        })
        .unwrap_or_default();
    found.sort_by(|a, b| crate::catalog::compare_versions(&b.name, &a.name));
    found
}

/// Downloads (or reuses from `downloads`), checks and unpacks `version` of
/// `service` into `bin`, and returns the new install folder.
pub fn install(
    bin: &Path,
    downloads: &Path,
    service: &Service,
    version: &Version,
    fetch: &dyn Fetch,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<PathBuf, String> {
    let target = target();
    let download = version.downloads.get(&target).ok_or_else(|| {
        format!(
            "{} {} has no download for {target}",
            service.name, version.version
        )
    })?;
    let folder = bin.join(service.folder());
    let dest = folder.join(catalog::install_name(service, version));
    if dest.exists() {
        return Err(format!(
            "{} {} is already installed in {}",
            service.name,
            version.version,
            dest.display()
        ));
    }
    let archive = obtain(downloads, download, fetch, progress)?;
    let root = download
        .root(&service.exe)
        .ok_or_else(|| format!("the catalog entry for {} is not valid", service.name))?;
    let partial = folder.join(format!(
        ".{}.partial",
        catalog::install_name(service, version)
    ));
    let _ = fs::remove_dir_all(&partial);
    fs::create_dir_all(&partial)
        .map_err(|e| format!("cannot create {}: {e}", partial.display()))?;
    let placed = if download.is_archive() {
        unpack(&archive, &root, &partial)
    } else {
        // The program itself: copied in under its catalog name.
        let to = partial.join(&service.exe);
        fs::copy(&archive, &to)
            .map(drop)
            .map_err(|e| format!("cannot write {}: {e}", to.display()))
    };
    let result = placed.and_then(|()| {
        let exe = catalog::program(&partial, &service.exe);
        if exe.is_file() {
            Ok(())
        } else {
            Err(format!(
                "the archive has no {} where the catalog says",
                service.exe
            ))
        }
    });
    if let Err(e) = result {
        let _ = fs::remove_dir_all(&partial);
        return Err(e);
    }
    fs::rename(&partial, &dest).map_err(|e| {
        let _ = fs::remove_dir_all(&partial);
        format!("cannot move the new version to {}: {e}", dest.display())
    })?;
    Ok(dest)
}

/// Removes an installed version's folder.
pub fn remove(installed: &Installed) -> Result<(), String> {
    fs::remove_dir_all(&installed.path)
        .map_err(|e| format!("cannot remove {}: {e}", installed.path.display()))
}

/// The archive in `downloads`, downloaded when it is missing or does not
/// match its checksum.
pub(crate) fn obtain(
    downloads: &Path,
    download: &Download,
    fetch: &dyn Fetch,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<PathBuf, String> {
    fs::create_dir_all(downloads)
        .map_err(|e| format!("cannot create {}: {e}", downloads.display()))?;
    let file = downloads.join(download.file_name());
    if sha256_file(&file).is_ok_and(|sum| sum == download.sha256) {
        return Ok(file);
    }
    let partial = downloads.join(format!("{}.partial", download.file_name()));
    let mut failures = Vec::new();
    for url in download.urls() {
        let fetched = File::create(&partial)
            .map_err(|e| format!("cannot write {}: {e}", partial.display()))
            .and_then(|mut out| {
                fetch.fetch(url, &mut out, progress)?;
                out.flush().map_err(|e| e.to_string())
            });
        match fetched.and_then(|()| sha256_file(&partial).map_err(|e| e.to_string())) {
            Ok(sum) if sum == download.sha256 => {
                fs::rename(&partial, &file)
                    .map_err(|e| format!("cannot write {}: {e}", file.display()))?;
                return Ok(file);
            }
            Ok(sum) => failures.push(format!(
                "{url}: the file's SHA-256 is {sum}, the catalog expects {}",
                download.sha256
            )),
            Err(e) => failures.push(format!("{url}: {e}")),
        }
    }
    let _ = fs::remove_file(&partial);
    Err(format!("download failed:\n  {}", failures.join("\n  ")))
}

pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 1 << 16];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Unpacks the entries under `root` (a folder inside the archive, or empty
/// for all of it) into `into`, without `root` itself. Names that would land
/// outside `into` are refused.
pub(crate) fn unpack(archive: &Path, root: &str, into: &Path) -> Result<(), String> {
    let file =
        File::open(archive).map_err(|e| format!("cannot open {}: {e}", archive.display()))?;
    let mut zip = zip::ZipArchive::new(file)
        .map_err(|e| format!("{} is not a ZIP: {e}", archive.display()))?;
    let mut total = 0u64;
    for index in 0..zip.len() {
        let mut entry = zip
            .by_index(index)
            .map_err(|e| format!("{}: {e}", archive.display()))?;
        let Some(name) = entry.enclosed_name() else {
            return Err(format!(
                "{} holds a file outside its folder ({})",
                archive.display(),
                entry.name().map(|n| n.into_owned()).unwrap_or_default()
            ));
        };
        let Some(relative) = strip_root(&name, root) else {
            continue;
        };
        if relative.as_os_str().is_empty() {
            continue;
        }
        let path = into.join(&relative);
        if entry.is_dir() {
            fs::create_dir_all(&path)
                .map_err(|e| format!("cannot create {}: {e}", path.display()))?;
            continue;
        }
        total += entry.size();
        if total > MAX_UNPACKED {
            return Err(format!("{} unpacks to more than 4 GB", archive.display()));
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
        let mut out =
            File::create(&path).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        io::copy(&mut entry, &mut out)
            .map_err(|e| format!("cannot unpack {}: {e}", path.display()))?;
    }
    Ok(())
}

/// `name` without the folder `root` (`Apache24/`), or None when it is outside it.
fn strip_root(name: &Path, root: &str) -> Option<PathBuf> {
    let mut components = name
        .components()
        .filter(|c| matches!(c, Component::Normal(_)));
    for part in root.split('/').filter(|p| !p.is_empty()) {
        match components.next() {
            Some(Component::Normal(c)) if c.eq_ignore_ascii_case(part) => {}
            _ => return None,
        }
    }
    Some(components.collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use zip::write::SimpleFileOptions;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("haskone-install-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A ZIP like Apache Lounge's: a top folder with the program, and a
    /// readme beside it.
    fn archive(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut bytes = io::Cursor::new(Vec::new());
        let mut zip = zip::ZipWriter::new(&mut bytes);
        for (name, data) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap();
        bytes.into_inner()
    }

    fn sha(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    struct Serve {
        bytes: Vec<u8>,
        calls: Cell<u32>,
        fail_first: bool,
    }

    impl Fetch for Serve {
        fn fetch(
            &self,
            _url: &str,
            to: &mut dyn Write,
            progress: &mut dyn FnMut(u64, Option<u64>),
        ) -> Result<(), String> {
            self.calls.set(self.calls.get() + 1);
            if self.fail_first && self.calls.get() == 1 {
                return Err("404".into());
            }
            to.write_all(&self.bytes).map_err(|e| e.to_string())?;
            progress(self.bytes.len() as u64, Some(self.bytes.len() as u64));
            Ok(())
        }
    }

    fn service(bytes: &[u8]) -> Service {
        let exe = format!("Apache24/bin/httpd.{}", std::env::consts::EXE_EXTENSION);
        catalog::parse(&format!(
            r#"
id = "apache"
name = "Apache"
kind = "web"
exe = "bin/httpd"
[[versions]]
version = "2.4.72"
[versions.{}]
url = "https://example.org/httpd.zip"
mirrors = ["https://mirror.example.org/old/httpd.zip"]
sha256 = "{}"
entry = "{exe}"
"#,
            target(),
            sha(bytes)
        ))
        .unwrap()
    }

    fn apache_zip() -> Vec<u8> {
        let exe = format!("Apache24/bin/httpd.{}", std::env::consts::EXE_EXTENSION);
        archive(&[
            ("ReadMe.txt", b"read me"),
            (&exe, b"program"),
            ("Apache24/conf/httpd.conf", b"conf"),
        ])
    }

    #[test]
    fn installs_the_folder_the_entry_names_and_reuses_the_download() {
        let dir = scratch("ok");
        let bytes = apache_zip();
        let service = service(&bytes);
        let serve = Serve {
            bytes,
            calls: Cell::new(0),
            fail_first: true,
        };
        let mut seen = 0;
        let home = install(
            &dir.join("bin"),
            &dir.join("downloads"),
            &service,
            &service.versions[0],
            &serve,
            &mut |done, _| seen = done,
        )
        .unwrap();
        assert_eq!(home, dir.join("bin/apache/apache-2.4.72"));
        assert!(home.join("conf/httpd.conf").is_file());
        assert!(!home.join("ReadMe.txt").exists());
        assert!(seen > 0);
        // The first address failed; the mirror served it.
        assert_eq!(serve.calls.get(), 2);
        let found = installed(&dir.join("bin"), &service);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].version.as_deref(), Some("2.4.72"));

        // Installed again after removal: the checked download is reused.
        remove(&found[0]).unwrap();
        install(
            &dir.join("bin"),
            &dir.join("downloads"),
            &service,
            &service.versions[0],
            &serve,
            &mut |_, _| {},
        )
        .unwrap();
        assert_eq!(serve.calls.get(), 2);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_wrong_checksum_unpacks_nothing() {
        let dir = scratch("sum");
        let service = service(b"not the archive");
        let serve = Serve {
            bytes: apache_zip(),
            calls: Cell::new(0),
            fail_first: false,
        };
        let error = install(
            &dir.join("bin"),
            &dir.join("downloads"),
            &service,
            &service.versions[0],
            &serve,
            &mut |_, _| {},
        )
        .unwrap_err();
        assert!(error.contains("SHA-256"), "{error}");
        assert!(installed(&dir.join("bin"), &service).is_empty());
        assert!(
            !dir.join("bin/apache").exists()
                || fs::read_dir(dir.join("bin/apache"))
                    .unwrap()
                    .next()
                    .is_none()
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_archive_without_the_program_leaves_no_folder() {
        let dir = scratch("missing");
        let bytes = archive(&[("Apache24/conf/httpd.conf", b"conf")]);
        let service = service(&bytes);
        let serve = Serve {
            bytes,
            calls: Cell::new(0),
            fail_first: false,
        };
        assert!(
            install(
                &dir.join("bin"),
                &dir.join("downloads"),
                &service,
                &service.versions[0],
                &serve,
                &mut |_, _| {},
            )
            .is_err()
        );
        assert_eq!(fs::read_dir(dir.join("bin/apache")).unwrap().count(), 0);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn strips_only_the_named_root() {
        assert_eq!(
            strip_root(Path::new("Apache24/bin/httpd.exe"), "Apache24/"),
            Some(PathBuf::from("bin/httpd.exe"))
        );
        assert_eq!(strip_root(Path::new("ReadMe.txt"), "Apache24/"), None);
        assert_eq!(
            strip_root(Path::new("php-cgi.exe"), ""),
            Some(PathBuf::from("php-cgi.exe"))
        );
    }
}
