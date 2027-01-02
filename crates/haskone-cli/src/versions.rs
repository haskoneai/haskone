//! `versions`, `install`, `remove`, `use` and `import-laragon`: the catalog's
//! versions in `bin/`, which one each server runs, and the Laragon import
//! (milestone M3 of docs/project/phase-1-plan.md).

use haskone_core::CLI;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use haskone_core::catalog::{self, Service};
use haskone_core::install::{self, Fetch, Installed};
use haskone_core::laragon::{self, Data};
use haskone_core::part::Part;
use haskone_core::stack::{self, Stack};
use haskone_core::versions::{self, Mark, Progress, in_use, same};
use haskone_core::xampp;

use crate::{PLATFORM, load, running, running_part};

/// Downloads over HTTPS with the system's TLS and proxy settings.
pub(crate) struct Http {
    client: reqwest::blocking::Client,
}

impl Http {
    pub(crate) fn new() -> Result<Self, String> {
        let client = reqwest::blocking::Client::builder()
            .user_agent(concat!(
                haskone_brand::token!(),
                "-dev/",
                env!("CARGO_PKG_VERSION")
            ))
            .connect_timeout(Duration::from_secs(30))
            // Large archives on slow lines: no limit on the whole transfer.
            .timeout(None)
            .https_only(true)
            .build()
            .map_err(|e| format!("cannot set up downloads: {e}"))?;
        Ok(Self { client })
    }
}

impl Fetch for Http {
    fn fetch(
        &self,
        url: &str,
        to: &mut dyn Write,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<(), String> {
        let mut response = self
            .client
            .get(url)
            .send()
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;
        let total = response.content_length();
        let mut done = 0u64;
        let mut buffer = vec![0; 1 << 16];
        loop {
            let read =
                std::io::Read::read(&mut response, &mut buffer).map_err(|e| e.to_string())?;
            if read == 0 {
                break;
            }
            to.write_all(&buffer[..read]).map_err(|e| e.to_string())?;
            done += read as u64;
            progress(done, total);
        }
        Ok(())
    }
}

fn service<'a>(services: &'a [Service], id: &str) -> Result<&'a Service, String> {
    catalog::find(services, id).ok_or_else(|| {
        let ids: Vec<&str> = services.iter().map(|s| catalog::shown_id(&s.id)).collect();
        format!(
            "No service {id:?} in the catalog; it has {}.",
            ids.join(", ")
        )
    })
}

/// `versions [service]`: the catalog's versions, what is installed and what
/// runs (`haskone_core::versions`, which the app's Localhost page shows too).
pub fn versions(root: &Path, only: Option<&str>) -> Result<(), String> {
    let stack = load(root)?;
    let services = catalog::builtin();
    // A service id shows that one; a folder (`database`) every service that
    // installs into it, MariaDB and MySQL. The whole catalog goes to `list`,
    // which needs it to tell their installs apart.
    let only = match only {
        Some(id) => {
            let found = service(&services, id)?;
            Some(if id == catalog::AI_ROUTER_SHOWN {
                found.id.as_str()
            } else {
                id
            })
        }
        None => None,
    };
    let shown = |s: &versions::ServiceVersions| match only {
        None => true,
        Some(id) if services.iter().any(|c| c.id == id) => s.id == id,
        Some(folder) => s.folder == folder,
    };
    for service in versions::list(&stack, &services, &install::target())
        .into_iter()
        .filter(shown)
    {
        println!("{} ({})", service.name, catalog::shown_id(&service.id));
        for row in &service.rows {
            let mark = match row.mark {
                Mark::InUse => "in use",
                Mark::Installed => "installed",
                Mark::NotForThisSystem => "not for this system",
                Mark::Available => "",
            };
            match (&row.version, &row.folder) {
                (Some(version), _) => println!("  {version:<10} {mark}"),
                // Installs the catalog does not list: unpacked by hand, or older.
                (None, Some(folder)) => {
                    println!("  {:<10} {mark} (bin/{}/{folder})", "-", service.folder)
                }
                (None, None) => {}
            }
        }
        if let Some(run) = &service.elsewhere {
            println!("  in use from {}", run.display());
        }
    }
    Ok(())
}

fn compare(a: &str, b: &str) -> std::cmp::Ordering {
    let numbers = |s: &str| -> Vec<u64> {
        s.split(|c: char| !c.is_ascii_digit())
            .filter_map(|p| p.parse().ok())
            .collect()
    };
    numbers(a).cmp(&numbers(b))
}

/// `install <service> [version]`: the newest catalog version unless one is named.
pub fn install(root: &Path, id: Option<&str>, wanted: Option<&str>) -> Result<(), String> {
    let Some(id) = id else {
        return Err(concat!(
            "Name a service: ",
            haskone_brand::cli!(),
            " install php 8.4"
        )
        .into());
    };
    let stack = load(root)?;
    let services = catalog::builtin();
    let service = service(&services, id)?;
    let version = match wanted {
        Some(wanted) => service.find(wanted).ok_or_else(|| {
            let all: Vec<&str> = service
                .versions
                .iter()
                .map(|v| v.version.as_str())
                .collect();
            format!(
                "The catalog has no {} {wanted}; it has {}.",
                service.name,
                all.join(", ")
            )
        })?,
        None => service.newest(),
    };
    println!("Installing {} {}", service.name, version.version);
    // The Localhost page follows the install through this file.
    let mut progress = Progress {
        pid: std::process::id(),
        version: version.version.clone(),
        done: 0,
        total: None,
        error: None,
    };
    let _ = versions::write_progress(root, &service.id, &progress);
    let http = match Http::new() {
        Ok(http) => http,
        Err(e) => return Err(failed(root, &service.id, &mut progress, e)),
    };
    let mut last = Instant::now() - Duration::from_secs(1);
    let mut shown = false;
    let home = install::install(
        &stack.path("bin"),
        &stack.path("downloads"),
        service,
        version,
        &http,
        &mut |done, total| {
            if last.elapsed() < Duration::from_millis(500) {
                return;
            }
            last = Instant::now();
            shown = true;
            progress.done = done;
            progress.total = total;
            let _ = versions::write_progress(root, &service.id, &progress);
            let mb = |n: u64| n as f64 / 1_048_576.0;
            match total {
                Some(total) => print!("\r  {:.1} of {:.1} MB", mb(done), mb(total)),
                None => print!("\r  {:.1} MB", mb(done)),
            }
            let _ = std::io::stdout().flush();
        },
    );
    if shown {
        println!();
    }
    let home = match home {
        Ok(home) => home,
        Err(e) => return Err(failed(root, &service.id, &mut progress, e)),
    };
    versions::clear_progress(root, &service.id);
    println!("Checked (SHA-256) and installed in {}.", home.display());
    // phpMyAdmin's settings and bin\\composer.cmd work before the next start.
    if let Ok(stack) = load(root) {
        stack.write_tools();
    }
    let section = service.folder();
    let configured = match section {
        "apache" => !stack.config.apache.home.as_os_str().is_empty(),
        "nginx" => !stack.config.nginx.home.as_os_str().is_empty(),
        "php" => !stack.config.php.home.as_os_str().is_empty(),
        "database" => !stack.config.database.home.as_os_str().is_empty(),
        _ => false,
    };
    if configured {
        println!(
            "[{section}] home in {} names another install: run `{CLI} use {} {}` to switch.",
            stack::CONFIG_FILE,
            service.id,
            version.version
        );
    }
    Ok(())
}

/// Leaves why an install failed in its progress file for the Localhost
/// page, and returns the error.
pub(crate) fn failed(root: &Path, id: &str, progress: &mut Progress, error: String) -> String {
    progress.error = Some(error.clone());
    let _ = versions::write_progress(root, id, progress);
    error
}

/// The install folder `wanted` names: a folder name in `bin/<folder>/`, a
/// catalog version installed there, or a version of one beside the
/// configured install (a Laragon `bin/php` folder).
fn find_install(stack: &Stack, folder: &str, wanted: &str) -> Result<PathBuf, String> {
    let mut places = vec![stack.path("bin").join(folder)];
    if let Some(current) = in_use(stack, folder)
        && let Some(parent) = current.parent()
        && !places.iter().any(|p| same(p, parent))
    {
        places.push(parent.to_path_buf());
    }
    let mut candidates: Vec<PathBuf> = places
        .iter()
        .filter_map(|place| fs::read_dir(place).ok())
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .filter(|p| {
            !p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        })
        .collect();
    if let Some(exact) = candidates.iter().find(|p| {
        p.file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case(wanted))
    }) {
        return Ok(exact.clone());
    }
    candidates.retain(|p| {
        p.file_name()
            .and_then(|n| stack::folder_version(&n.to_string_lossy()))
            .is_some_and(|v| catalog::version_matches(&v, wanted))
    });
    candidates.sort_by(|a, b| compare(&b.to_string_lossy(), &a.to_string_lossy()));
    candidates.into_iter().next().ok_or_else(|| {
        format!(
            "No {folder} {wanted} is installed in {}: run `{CLI} install {folder} {wanted}` first.",
            places
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(" or ")
        )
    })
}

/// `use <service> <version> [--site <name>]`: which install a server runs,
/// or which PHP one site runs.
pub fn use_version(root: &Path, args: &[String]) -> Result<(), String> {
    let mut args = args.to_vec();
    let site = match args.iter().position(|a| a == "--site") {
        Some(at) if at + 1 < args.len() => {
            let name = args.remove(at + 1);
            args.remove(at);
            Some(name)
        }
        Some(_) => return Err("--site needs a site name".into()),
        None => None,
    };
    let (Some(id), Some(wanted)) = (args.first(), args.get(1)) else {
        return Err(concat!(
            "Usage: ",
            haskone_brand::cli!(),
            " use <service> <version> [--site <name>]"
        )
        .into());
    };
    let stack = load(root)?;
    // `use php default --site shop`: the site runs the [php] one again.
    if wanted == "default"
        && let Some(site) = &site
    {
        if id != "php" {
            return Err("--site works with php only.".into());
        }
        let (sites, _) = stack.sites();
        if !sites.iter().any(|s| &s.name == site) {
            return Err(format!("No site {site} in {}.", stack.www().display()));
        }
        stack::clear_setting(root, &["sites", site], "php").map_err(|p| p.message)?;
        println!("Site {site} now runs the stack's PHP.");
        if running(root).is_some() {
            println!("Restart the stack to apply it: {CLI} stop, then {CLI} start.");
        }
        return Ok(());
    }
    let services = catalog::builtin();
    let folder = catalog::find(&services, id)
        .map(|s| s.folder().to_owned())
        .unwrap_or_else(|| id.to_owned());
    if !["apache", "nginx", "php", "database"].contains(&folder.as_str()) {
        return Err(format!(
            "{id} is not a server of the stack (apache, nginx, php, database)."
        ));
    }
    let home = find_install(&stack, &folder, wanted)?;
    let value = home
        .strip_prefix(&stack.root)
        .map(Path::to_path_buf)
        .unwrap_or_else(|_| home.clone());
    let value = value.to_string_lossy().replace('\\', "/");
    match site {
        Some(site) => {
            if folder != "php" {
                return Err("--site works with php only.".into());
            }
            let (sites, _) = stack.sites();
            if !sites.iter().any(|s| s.name == site) {
                return Err(format!("No site {site} in {}.", stack.www().display()));
            }
            stack::set_setting(root, &["sites", &site], "php", &value).map_err(|p| p.message)?;
            println!("Site {site} now runs PHP from {}.", home.display());
        }
        None => {
            stack::set_setting(root, &[&folder], "home", &value).map_err(|p| p.message)?;
            println!("[{folder}] now runs {}.", home.display());
        }
    }
    if running(root).is_some() {
        println!("Restart the stack to apply it: {CLI} stop, then {CLI} start.");
    }
    Ok(())
}

/// `remove <service> <version>`: a version installed in `bin/`, unless it is in use.
pub fn remove(root: &Path, id: Option<&str>, wanted: Option<&str>) -> Result<(), String> {
    let (Some(id), Some(wanted)) = (id, wanted) else {
        return Err(concat!(
            "Usage: ",
            haskone_brand::cli!(),
            " remove <service> <version>"
        )
        .into());
    };
    let stack = load(root)?;
    let services = catalog::builtin();
    let service = service(&services, id)?;
    let installed = install::installed(&stack.path("bin"), service);
    let found: Vec<&Installed> = installed
        .iter()
        .filter(|i| {
            i.name.eq_ignore_ascii_case(wanted)
                || i.version.as_deref() == Some(wanted)
                || i.version
                    .as_deref()
                    .is_some_and(|v| catalog::version_matches(v, wanted))
        })
        .collect();
    let target = match found.as_slice() {
        [] => {
            return Err(format!(
                "No {} {wanted} is installed in {}.",
                service.name,
                stack.path("bin").join(service.folder()).display()
            ));
        }
        [one] => *one,
        many => {
            let names: Vec<&str> = many.iter().map(|i| i.name.as_str()).collect();
            return Err(format!("{wanted} matches {}: name one.", names.join(", ")));
        }
    };
    let part = Part::of_service(&service.id);
    if running_part(root, part).is_some() {
        return Err(format!("Stop it first: {}.", crate::typed("stop", part)));
    }
    if in_use(&stack, service.folder()).is_some_and(|run| same(&run, &target.path)) {
        return Err(format!(
            "{} is the {} the stack runs: `{CLI} use` another version first.",
            target.name, service.name
        ));
    }
    install::remove(target)?;
    println!("Removed {}.", target.path.display());
    Ok(())
}

/// Another local stack a new one is set up from.
#[derive(Clone, Copy)]
pub enum Source {
    Laragon,
    Xampp,
}

impl Source {
    fn name(self) -> &'static str {
        match self {
            Self::Laragon => "Laragon",
            Self::Xampp => "XAMPP",
        }
    }

    fn command(self) -> &'static str {
        match self {
            Self::Laragon => "import-laragon",
            Self::Xampp => "import-xampp",
        }
    }
}

/// `import-laragon` or `import-xampp` `<folder> [--data copy|use|skip] [--force]`.
pub fn import_stack(root: &Path, args: &[String], source: Source) -> Result<(), String> {
    let name = source.name();
    let mut folder = None;
    let mut data = Data::Copy;
    let mut force = false;
    let mut words = args.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--data" => {
                data = match words.next().map(String::as_str) {
                    Some("copy") => Data::Copy,
                    Some("use") => Data::Use,
                    Some("skip") => Data::Skip,
                    _ => return Err("--data takes copy, use or skip".into()),
                };
            }
            "--force" => force = true,
            other if folder.is_none() => folder = Some(PathBuf::from(other)),
            other => return Err(format!("Unexpected {other:?}")),
        }
    }
    let Some(laragon) = folder else {
        return Err(format!(
            "Usage: {CLI} {} <{name} folder> [--data copy|use|skip] [--force]",
            source.command()
        ));
    };
    let laragon = std::path::absolute(&laragon).unwrap_or(laragon);
    if same(&laragon, root) || root.starts_with(&laragon) {
        return Err(format!(
            "The stack folder must be outside the {name} folder."
        ));
    }
    stack::adopt_earlier_config(root);
    let config_path = root.join(stack::CONFIG_FILE);
    if config_path.exists() && !force {
        return Err(format!(
            "{} exists; pass --force to replace it.",
            config_path.display()
        ));
    }
    if running(root).is_some() {
        return Err(concat!("Stop the stack first: ", haskone_brand::cli!(), " stop.").into());
    }
    let import = match source {
        Source::Laragon => laragon::import(&laragon, data)?,
        Source::Xampp => xampp::import(&laragon, data)?,
    };
    let copy_to = root.join("data").join(import.flavor);
    if let (Data::Copy, Some(source)) = (data, &import.data) {
        if copy_to.exists() {
            return Err(format!(
                "{} already holds databases; move it away, or import with --data skip.",
                copy_to.display()
            ));
        }
        // A copy of a running server's files may be inconsistent.
        let probe = ["ibdata1", "mysql.ibd", "aria_log_control"]
            .iter()
            .map(|name| source.join(name))
            .find(|path| path.is_file());
        if let Some(probe) = probe {
            match PLATFORM.file_lockers(&probe) {
                Ok(holders) if !holders.is_empty() => {
                    let who: Vec<String> = holders.iter().map(ToString::to_string).collect();
                    return Err(format!(
                        "{name}'s database is running ({} holds {}): stop it in {name}, then import again.",
                        who.join(", "),
                        probe.display()
                    ));
                }
                Ok(_) => {}
                Err(e) => {
                    return Err(format!(
                        "Cannot check whether {name}'s database is running ({e}); stop it, or import with --data skip."
                    ));
                }
            }
        }
    }
    fs::create_dir_all(root).map_err(|e| format!("cannot create {}: {e}", root.display()))?;
    if let (Data::Copy, Some(source)) = (data, &import.data) {
        println!("Copying {} to {}", source.display(), copy_to.display());
        let partial = root
            .join("data")
            .join(format!(".{}.partial", import.flavor));
        let _ = fs::remove_dir_all(&partial);
        let copied = copy_tree(source, &partial).and_then(|bytes| {
            fs::rename(&partial, &copy_to)
                .map(|()| bytes)
                .map_err(|e| format!("cannot move {} into place: {e}", partial.display()))
        });
        match copied {
            Ok(bytes) => println!("  {:.1} MB copied.", bytes as f64 / 1_048_576.0),
            Err(e) => {
                let _ = fs::remove_dir_all(&partial);
                return Err(e);
            }
        }
    }
    fs::write(&config_path, &import.config)
        .map_err(|e| format!("cannot write {}: {e}", config_path.display()))?;
    println!("Wrote {}.", config_path.display());
    for note in &import.notes {
        println!("  - {note}");
    }
    if !import.workers.is_empty() {
        println!("Workers from {name}'s Procfile:");
        for worker in &import.workers {
            let state = if worker.enabled { "on" } else { "off" };
            println!("  {:<24} {state:<4} {}", worker.name, worker.command);
        }
    }
    let stack = load(root)?;
    let (sites, skipped) = stack.sites();
    println!(
        "{} sites in {}{}.",
        sites.len(),
        stack.www().display(),
        if skipped.is_empty() {
            String::new()
        } else {
            format!(" ({} folders skipped; see `{CLI} sites`)", skipped.len())
        }
    );
    println!(
        "{name}'s ports are kept: stop {name} before `{CLI} start`, or change the ports in {}.",
        stack::CONFIG_FILE
    );
    Ok(())
}

/// Copies a folder tree; returns the bytes copied.
fn copy_tree(from: &Path, to: &Path) -> Result<u64, String> {
    fs::create_dir_all(to).map_err(|e| format!("cannot create {}: {e}", to.display()))?;
    let mut bytes = 0;
    for entry in fs::read_dir(from).map_err(|e| format!("cannot read {}: {e}", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            bytes += copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            bytes += fs::copy(entry.path(), &target)
                .map_err(|e| format!("cannot copy {}: {e}", entry.path().display()))?;
        }
    }
    Ok(bytes)
}

/// What a first setup installs: what a PHP site needs, and the tools to
/// look after its database and its packages.
const DEFAULTS: [&str; 5] = ["apache", "php", "mariadb", "phpmyadmin", "composer"];

/// `setup`: the stack folder with `init`, then the newest catalog version
/// of each server it needs that has no install yet, one after another. A
/// server run from elsewhere (a Laragon folder) or turned off is left
/// alone, so it is safe to run again; the app runs it in the background
/// and follows each install's progress file.
pub fn setup(root: &Path) -> Result<(), String> {
    if !stack::has_config(root) {
        crate::init(root)?;
    }
    let stack = load(root)?;
    let services = catalog::builtin();
    let missing: Vec<String> = versions::list(&stack, &services, &install::target())
        .into_iter()
        .filter(|s| DEFAULTS.contains(&s.id.as_str()))
        .filter(|s| s.enabled && s.elsewhere.is_none())
        .filter(|s| !s.rows.iter().any(|r| r.mark == versions::Mark::InUse))
        .map(|s| s.id)
        .collect();
    if missing.is_empty() {
        println!("Everything the stack needs is installed.");
    }
    for id in missing {
        install(root, Some(&id), None)?;
    }
    Ok(())
}
