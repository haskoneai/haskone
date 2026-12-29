//! Import from Laragon (docs/project/phase-1-plan.md, section 5): reads a
//! Laragon folder's settings (`usr/laragon.ini`), servers (`bin/`), sites
//! folder, database folder (`data/`) and workers (`usr/Procfile`), and writes
//! a `haskone.toml` that runs the same sites with the same servers.
//!
//! The importer only reads. It never runs, copies or changes `laragon.exe`
//! or anything else in the Laragon folder; the stack it sets up runs
//! Laragon's open-source servers in place with its own configuration, logs
//! and (unless the user asks otherwise) its own copy of the databases.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::catalog::compare_versions;
use crate::workers::{self, Worker};

/// What to do with Laragon's databases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Data {
    /// Copy Laragon's data folder into the stack (the caller copies it,
    /// after checking that Laragon's database is not running).
    Copy,
    /// Use Laragon's data folder in place. Meant for a copy of a Laragon
    /// folder: the database server then writes to it.
    Use,
    /// Start with an empty database.
    Skip,
}

/// The result of reading a Laragon folder.
#[derive(Debug, Clone)]
pub struct Import {
    /// The new `haskone.toml`.
    pub config: String,
    /// Laragon's data folder for the database, when one was found.
    pub data: Option<PathBuf>,
    /// The flavor folder name its copy goes to (`mysql`, `mariadb`).
    pub flavor: &'static str,
    /// What was found and what was left out, for the user.
    pub notes: Vec<String>,
    pub workers: Vec<Worker>,
}

/// An INI file as sections of `key=value`, keys in lowercase.
type Ini = BTreeMap<String, BTreeMap<String, String>>;

fn parse_ini(text: &str) -> Ini {
    let mut ini = Ini::new();
    let mut section = String::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with([';', '#']) {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.trim().to_ascii_lowercase();
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            ini.entry(section.clone())
                .or_default()
                .insert(key.trim().to_ascii_lowercase(), value.trim().to_owned());
        }
    }
    ini
}

fn get<'a>(ini: &'a Ini, section: &str, key: &str) -> Option<&'a str> {
    ini.get(section)?
        .get(key)
        .map(String::as_str)
        .filter(|v| !v.is_empty())
}

/// Laragon writes `-1` for on and `0` for off.
fn on(ini: &Ini, section: &str, default: bool) -> bool {
    match get(ini, section, "use") {
        Some(value) => value != "0" && !value.eq_ignore_ascii_case("false"),
        None => default,
    }
}

fn port(ini: &Ini, section: &str, keys: &[&str]) -> Option<u16> {
    keys.iter()
        .find_map(|key| get(ini, section, key))
        .and_then(|v| v.parse().ok())
}

/// The version folder in `bin/<service>/`: the one the settings name
/// (`[php] Version=...`), else the newest.
fn pick(bin: &Path, service: &str, ini: &Ini, exe: &[&str]) -> Option<PathBuf> {
    let dir = bin.join(service);
    let mut versions: Vec<PathBuf> = fs::read_dir(&dir)
        .ok()?
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .filter(|home| {
            exe.iter().any(|exe| {
                home.join(exe)
                    .with_extension(std::env::consts::EXE_EXTENSION)
                    .is_file()
            })
        })
        .collect();
    versions.sort_by(|a, b| compare_versions(&b.to_string_lossy(), &a.to_string_lossy()));
    if let Some(wanted) = get(ini, service, "version")
        && let Some(found) = versions.iter().find(|v| {
            v.file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case(wanted))
        })
    {
        return Some(found.clone());
    }
    versions.into_iter().next()
}

/// `mysql-8.4.3-winx64` gives `8.4`.
fn major_minor(name: &str) -> Option<String> {
    let start = name.find(|c: char| c.is_ascii_digit())?;
    let mut parts = name[start..]
        .split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty());
    Some(format!("{}.{}", parts.next()?, parts.next()?))
}

/// Reads the Laragon folder at `laragon`. `data` decides how the stack's
/// `[database]` section refers to Laragon's databases.
pub fn import(laragon: &Path, data: Data) -> Result<Import, String> {
    let settings = laragon.join("usr").join("laragon.ini");
    let bin = laragon.join("bin");
    if !bin.is_dir() {
        return Err(format!(
            "{} is not a Laragon folder: it has no bin folder",
            laragon.display()
        ));
    }
    let ini = match fs::read_to_string(&settings) {
        Ok(text) => parse_ini(&text),
        Err(_) => Ini::new(),
    };
    let mut notes = Vec::new();
    if ini.is_empty() {
        notes.push(format!(
            "{} was not found or is empty: Laragon's defaults are used.",
            settings.display()
        ));
    }
    let resolve = |value: &str| {
        let path = PathBuf::from(value);
        if path.is_absolute() {
            path
        } else {
            laragon.join(path)
        }
    };
    let www = get(&ini, "apache", "documentroot")
        .map(resolve)
        .unwrap_or_else(|| laragon.join("www"));

    let apache = pick(&bin, "apache", &ini, &["bin/httpd"]);
    let nginx = pick(&bin, "nginx", &ini, &["nginx"]);
    let php = pick(&bin, "php", &ini, &["php-cgi"]);
    let database = pick(&bin, "mysql", &ini, &["bin/mariadbd", "bin/mysqld"])
        .or_else(|| pick(&bin, "mariadb", &ini, &["bin/mariadbd", "bin/mysqld"]));

    let use_nginx = on(&ini, "nginx", false) && nginx.is_some();
    let use_apache = !use_nginx && on(&ini, "apache", true) && apache.is_some();
    if !use_nginx && on(&ini, "apache", true) && apache.is_none() {
        notes.push("No Apache was found in bin/apache: the web server is off.".into());
    }
    let https = get(&ini, "apache", "sslenabled").is_some_and(|v| v != "0");
    let http_port = port(&ini, "apache", &["port", "httpport"]).unwrap_or(80);
    let https_port = if https {
        port(&ini, "apache", &["sslport", "httpsport"]).unwrap_or(443)
    } else {
        0
    };
    let database_on = on(&ini, "mysql", true) && database.is_some();
    let database_port = port(&ini, "mysql", &["port"]).unwrap_or(3306);

    // Laragon keeps each server version's databases in <DataDir>/<flavor>-<major.minor>.
    let flavor = match &database {
        Some(home)
            if home
                .join("bin/mariadbd")
                .with_extension(std::env::consts::EXE_EXTENSION)
                .is_file() =>
        {
            "mariadb"
        }
        _ => "mysql",
    };
    let data_dir = get(&ini, "preferences", "datadir")
        .map(resolve)
        .unwrap_or_else(|| laragon.join("data"));
    let laragon_data = database.as_ref().and_then(|home| {
        let name = home.file_name()?.to_string_lossy().into_owned();
        let wanted = format!("{flavor}-{}", major_minor(&name)?);
        let exact = data_dir.join(&wanted);
        if exact.join("mysql").is_dir() {
            return Some(exact);
        }
        // Another version's folder of the same flavor, newest first.
        let mut others: Vec<PathBuf> = fs::read_dir(&data_dir)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with(flavor))
                    && p.join("mysql").is_dir()
            })
            .collect();
        others.sort_by(|a, b| compare_versions(&b.to_string_lossy(), &a.to_string_lossy()));
        others.into_iter().next()
    });
    if database_on && laragon_data.is_none() {
        notes.push(format!(
            "No databases were found in {}: the database starts empty.",
            data_dir.display()
        ));
    }

    let procfile = laragon.join("usr").join("Procfile");
    let workers = fs::read_to_string(&procfile)
        .map(|text| workers::parse_procfile(&text, laragon))
        .unwrap_or_default();
    for worker in &workers {
        if worker.command.contains('$') {
            notes.push(format!(
                "Worker {}: its command uses $NAME, which cmd does not expand; write %NAME% instead.",
                worker.name
            ));
        }
    }
    if laragon
        .join("etc")
        .join("apache2")
        .join("sites-enabled")
        .is_dir()
    {
        notes.push(
            "Laragon's own site files (etc/apache2/sites-enabled) are not read: \
             each folder in the sites folder becomes a site, as in Laragon."
                .into(),
        );
    }

    let quote = |path: &Path| toml::Value::String(path.to_string_lossy().into_owned()).to_string();
    let home = |path: &Option<PathBuf>| path.as_deref().map(quote).unwrap_or_else(|| "\"\"".into());
    let mut config = format!(
        "# Imported from the Laragon folder {}.\n\
         # Laragon's servers run in place; configuration, logs and certificates are this\n\
         # folder's own. Nothing in the Laragon folder is changed by the import.\n\n\
         www = {}\n\n\
         [apache]\nenabled = {use_apache}\nport = {http_port}\nhttps_port = {https_port}\nhome = {}\n\n\
         [nginx]\nenabled = {use_nginx}\nport = {http_port}\nhttps_port = {https_port}\nhome = {}\n\n\
         [php]\nenabled = {}\nhome = {}\n\n\
         [database]\nenabled = {database_on}\nport = {database_port}\nhome = {}\n",
        laragon.display(),
        quote(&www),
        home(&apache),
        home(&nginx),
        php.is_some(),
        home(&php),
        home(&database),
    );
    match (data, &laragon_data) {
        (Data::Use, Some(folder)) => {
            config.push_str(&format!(
                "# Laragon's databases, used in place.\ndata = {}\n",
                quote(folder)
            ));
        }
        (Data::Copy, Some(folder)) => notes.push(format!(
            "The databases in {} are copied into this stack.",
            folder.display()
        )),
        _ => {}
    }
    if php.is_none() {
        notes.push("No PHP was found in bin/php: PHP is off.".into());
    }
    for worker in &workers {
        config.push_str("\n[[workers]]\n");
        config.push_str(&worker_table(worker));
    }
    Ok(Import {
        config,
        data: laragon_data,
        flavor,
        notes,
        workers,
    })
}

/// One `[[workers]]` entry's lines, its environment as an inline table so
/// that it stays inside the entry.
fn worker_table(worker: &Worker) -> String {
    let text = |value: &str| toml::Value::String(value.to_owned()).to_string();
    let path = |value: &Path| text(&value.to_string_lossy());
    let mut out = format!(
        "name = {}\ncommand = {}\nenabled = {}\n",
        text(&worker.name),
        text(&worker.command),
        worker.enabled
    );
    if !worker.site.is_empty() {
        out.push_str(&format!("site = {}\n", text(&worker.site)));
    }
    if !worker.cwd.as_os_str().is_empty() {
        out.push_str(&format!("cwd = {}\n", path(&worker.cwd)));
    }
    if !worker.env_file.as_os_str().is_empty() {
        out.push_str(&format!("env_file = {}\n", path(&worker.env_file)));
    }
    if !worker.env.is_empty() {
        let pairs: Vec<String> = worker
            .env
            .iter()
            .map(|(name, value)| format!("{name} = {}", text(value)))
            .collect();
        out.push_str(&format!("env = {{ {} }}\n", pairs.join(", ")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stack::Config;

    fn exe(path: &Path) {
        let path = path.with_extension(std::env::consts::EXE_EXTENSION);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }

    /// A Laragon folder like a real one, with two PHP versions and MySQL.
    fn laragon(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("haskone-laragon-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        exe(&root.join("bin/apache/httpd-2.4.66-260223-Win64-VS18/bin/httpd"));
        exe(&root.join("bin/nginx/nginx-1.28.2/nginx"));
        exe(&root.join("bin/php/php-8.3.30-Win32-vs16-x64/php-cgi"));
        exe(&root.join("bin/php/php-8.4.12-nts-Win32-vs17-x64/php-cgi"));
        exe(&root.join("bin/mysql/mysql-8.4.3-winx64/bin/mysqld"));
        fs::create_dir_all(root.join("data/mysql-8.4/mysql")).unwrap();
        fs::create_dir_all(root.join("www/shop/public")).unwrap();
        fs::create_dir_all(root.join("usr")).unwrap();
        fs::write(
            root.join("usr/laragon.ini"),
            "[preferences]\nDataDir=data\n[mysql]\nUse=-1\n[apache]\nUse=-1\nSSLEnabled=-1\n",
        )
        .unwrap();
        fs::write(
            root.join("usr/Procfile"),
            "# Format:\nShop queue: autorun php artisan queue:work PWD=www\\shop\n",
        )
        .unwrap();
        root
    }

    #[test]
    fn imports_servers_sites_databases_and_workers() {
        let root = laragon("full");
        let import = import(&root, Data::Use).unwrap();
        let config: Config =
            toml::from_str(&import.config).unwrap_or_else(|e| panic!("{e}\n{}", import.config));
        assert_eq!(config.www, root.join("www"));
        assert!(config.apache.enabled);
        assert!(!config.nginx.enabled);
        assert_eq!(config.apache.https_port, 443);
        assert!(config.php.home.ends_with("php-8.4.12-nts-Win32-vs17-x64"));
        assert!(config.database.home.ends_with("mysql-8.4.3-winx64"));
        assert_eq!(config.database.data, root.join("data").join("mysql-8.4"));
        assert_eq!(import.flavor, "mysql");
        assert_eq!(config.workers.len(), 1);
        assert_eq!(config.workers[0].name, "shop-queue");
        assert!(config.workers[0].enabled);
        assert_eq!(config.workers[0].cwd, root.join("www").join("shop"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn copying_leaves_the_data_setting_out() {
        let root = laragon("copy");
        let import = import(&root, Data::Copy).unwrap();
        let config: Config = toml::from_str(&import.config).unwrap();
        assert!(config.database.data.as_os_str().is_empty());
        assert_eq!(import.data, Some(root.join("data").join("mysql-8.4")));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn follows_nginx_and_the_named_version() {
        let root = laragon("nginx");
        fs::write(
            root.join("usr/laragon.ini"),
            "[nginx]\nUse=-1\n[php]\nVersion=php-8.3.30-Win32-vs16-x64\n[apache]\nSSLEnabled=0\n",
        )
        .unwrap();
        let config: Config = toml::from_str(&import(&root, Data::Skip).unwrap().config).unwrap();
        assert!(config.nginx.enabled);
        assert!(!config.apache.enabled);
        assert_eq!(config.nginx.https_port, 0);
        assert!(config.php.home.ends_with("php-8.3.30-Win32-vs16-x64"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_folder_without_bin_is_not_laragon() {
        assert!(import(Path::new("/nonexistent-laragon"), Data::Skip).is_err());
    }

    #[test]
    fn major_minor_of_folder_names() {
        assert_eq!(major_minor("mysql-8.4.3-winx64").as_deref(), Some("8.4"));
        assert_eq!(
            major_minor("mariadb-11.4.14-winx64").as_deref(),
            Some("11.4")
        );
    }
}
