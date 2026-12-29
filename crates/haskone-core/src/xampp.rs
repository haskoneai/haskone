//! Import from XAMPP: reads an XAMPP folder's servers (`apache/`, `php/`,
//! `mysql/`), its sites folder (`htdocs/`), its ports (`httpd.conf`,
//! `extra/httpd-ssl.conf`, `mysql/bin/my.ini`) and its databases
//! (`mysql/data/`), and writes a `haskone.toml` that runs the same sites
//! with the same servers, as the Laragon import does (`laragon`).
//!
//! The importer only reads. Nothing in the XAMPP folder is run or changed:
//! the stack runs XAMPP's servers in place with its own configuration and
//! logs, and (unless the user asks otherwise) its own copy of the
//! databases. XAMPP's own Apache configuration and virtual hosts are not
//! read: each folder in `htdocs` becomes a site.

use std::fs;
use std::path::{Path, PathBuf};

use crate::laragon::{Data, Import};

fn exe(path: &Path) -> PathBuf {
    path.with_extension(std::env::consts::EXE_EXTENSION)
}

/// The first `Listen` port in an Apache configuration file: `Listen 80`,
/// `Listen 0.0.0.0:8080` or `Listen [::]:443`.
fn listen_port(text: &str) -> Option<u16> {
    text.lines().map(str::trim).find_map(|line| {
        let rest = line.strip_prefix("Listen")?;
        if !rest.starts_with(char::is_whitespace) {
            return None;
        }
        let address = rest.split_whitespace().next()?;
        address.rsplit(':').next()?.parse().ok()
    })
}

/// `port=3306` in the `[mysqld]` section of `my.ini`.
fn mysqld_port(text: &str) -> Option<u16> {
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line.eq_ignore_ascii_case("[mysqld]");
            continue;
        }
        if inside
            && let Some((key, value)) = line.split_once('=')
            && key.trim().eq_ignore_ascii_case("port")
        {
            return value.trim().parse().ok();
        }
    }
    None
}

/// Reads the XAMPP folder at `xampp`. `data` decides how the stack's
/// `[database]` section refers to XAMPP's databases.
pub fn import(xampp: &Path, data: Data) -> Result<Import, String> {
    let apache = xampp.join("apache");
    let php = xampp.join("php");
    let mysql = xampp.join("mysql");
    let has_apache = exe(&apache.join("bin").join("httpd")).is_file();
    let has_php = exe(&php.join("php-cgi")).is_file();
    let has_database = ["mariadbd", "mysqld"]
        .iter()
        .any(|name| exe(&mysql.join("bin").join(name)).is_file());
    if !has_apache && !has_php && !has_database {
        return Err(format!(
            "{} is not an XAMPP folder: it has no apache, php or mysql folder with its programs",
            xampp.display()
        ));
    }
    let mut notes = Vec::new();
    let read = |path: PathBuf| fs::read_to_string(path).unwrap_or_default();
    let conf = apache.join("conf");
    let http_port = listen_port(&read(conf.join("httpd.conf"))).unwrap_or(80);
    let https_port = listen_port(&read(conf.join("extra").join("httpd-ssl.conf"))).unwrap_or(0);
    let database_port = mysqld_port(&read(mysql.join("bin").join("my.ini"))).unwrap_or(3306);
    // XAMPP has shipped MariaDB since 5.6.x; its tools tell it apart.
    let flavor = if ["mariadbd", "mariadb-install-db", "mysql_install_db"]
        .iter()
        .any(|name| exe(&mysql.join("bin").join(name)).is_file())
    {
        "mariadb"
    } else {
        "mysql"
    };
    let data_dir = mysql.join("data");
    let found_data = (has_database && data_dir.join("mysql").is_dir()).then(|| data_dir.clone());
    if has_database && found_data.is_none() {
        notes.push(format!(
            "No databases were found in {}: the database starts empty.",
            data_dir.display()
        ));
    }
    if !has_apache {
        notes.push("No Apache was found in apache\\bin: the web server is off.".into());
    }
    if !has_php {
        notes.push("No PHP was found in php: PHP is off.".into());
    }
    notes.push(
        "XAMPP's own Apache configuration and virtual hosts are not read: \
         each folder in htdocs becomes a site."
            .into(),
    );
    let www = xampp.join("htdocs");
    let quote = |path: &Path| toml::Value::String(path.to_string_lossy().into_owned()).to_string();
    let home = |on: bool, path: &Path| if on { quote(path) } else { "\"\"".into() };
    let mut config = format!(
        "# Imported from the XAMPP folder {}.\n\
         # XAMPP's servers run in place; configuration, logs and certificates are this\n\
         # folder's own. Nothing in the XAMPP folder is changed by the import.\n\n\
         www = {}\n\n\
         [apache]\nenabled = {has_apache}\nport = {http_port}\nhttps_port = {https_port}\nhome = {}\n\n\
         [nginx]\nenabled = false\n\n\
         [php]\nenabled = {has_php}\nhome = {}\n\n\
         [database]\nenabled = {has_database}\nport = {database_port}\nhome = {}\n",
        xampp.display(),
        quote(&www),
        home(has_apache, &apache),
        home(has_php, &php),
        home(has_database, &mysql),
    );
    match (data, &found_data) {
        (Data::Use, Some(folder)) => {
            config.push_str(&format!(
                "# XAMPP's databases, used in place.\ndata = {}\n",
                quote(folder)
            ));
        }
        (Data::Copy, Some(folder)) => notes.push(format!(
            "The databases in {} are copied into this stack.",
            folder.display()
        )),
        _ => {}
    }
    Ok(Import {
        config,
        data: found_data,
        flavor,
        notes,
        workers: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }

    #[test]
    fn reads_the_ports_from_xampps_files() {
        assert_eq!(listen_port("#Listen 12\nListen 8080\n"), Some(8080));
        assert_eq!(listen_port("Listen 0.0.0.0:81"), Some(81));
        assert_eq!(listen_port("ListenBacklog 5\nListen [::]:443"), Some(443));
        assert_eq!(listen_port("ServerName x"), None);
        assert_eq!(
            mysqld_port("[client]\nport=1\n[mysqld]\nport= 3307\n"),
            Some(3307)
        );
        assert_eq!(mysqld_port("[client]\nport=1\n"), None);
    }

    #[test]
    fn imports_the_servers_sites_and_databases_in_place() {
        let xampp = std::env::temp_dir().join(format!("haskone-xampp-{}", std::process::id()));
        let _ = fs::remove_dir_all(&xampp);
        touch(&exe(&xampp.join("apache/bin/httpd")));
        touch(&exe(&xampp.join("php/php-cgi")));
        touch(&exe(&xampp.join("mysql/bin/mysqld")));
        touch(&exe(&xampp.join("mysql/bin/mysql_install_db")));
        fs::create_dir_all(xampp.join("mysql/data/mysql")).unwrap();
        fs::create_dir_all(xampp.join("apache/conf/extra")).unwrap();
        fs::write(xampp.join("apache/conf/httpd.conf"), "Listen 8081\n").unwrap();
        fs::write(
            xampp.join("apache/conf/extra/httpd-ssl.conf"),
            "Listen 4443\n",
        )
        .unwrap();
        let got = import(&xampp, Data::Copy).unwrap();
        assert_eq!(got.flavor, "mariadb");
        assert_eq!(got.data, Some(xampp.join("mysql/data")));
        let config: toml::Value = toml::from_str(&got.config).unwrap();
        assert_eq!(config["apache"]["port"].as_integer(), Some(8081));
        assert_eq!(config["apache"]["https_port"].as_integer(), Some(4443));
        assert_eq!(config["database"]["port"].as_integer(), Some(3306));
        assert!(config["www"].as_str().unwrap().ends_with("htdocs"));
        assert!(import(&std::env::temp_dir().join("no-xampp-here"), Data::Skip).is_err());
        let _ = fs::remove_dir_all(&xampp);
    }
}
