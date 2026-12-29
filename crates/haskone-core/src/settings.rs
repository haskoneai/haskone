//! The stack settings the app's Localhost page changes, by name, for
//! `haskone-dev set <setting> <value>`: the web server's HTTP and HTTPS
//! ports, the database's port, the sites folder and the local domain. Each is written to
//! `haskone.toml` keeping its comments; a port another server of the stack
//! already uses is refused. A running stack takes the change at its next
//! start.

use crate::stack::CONFIG_FILE;
use std::path::Path;

use crate::stack::{Problem, Stack, set_number, set_setting};

/// A setting `set` changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    /// The web server's HTTP port.
    HttpPort,
    /// Its HTTPS port; 0 turns HTTPS off.
    HttpsPort,
    DatabasePort,
    /// The sites folder, relative to the stack folder unless absolute.
    Www,
    /// The sites' local domain besides `.localhost` (`sites::DOMAINS`).
    Domain,
}

impl Setting {
    pub const ALL: [Self; 5] = [
        Self::HttpPort,
        Self::HttpsPort,
        Self::DatabasePort,
        Self::Www,
        Self::Domain,
    ];

    /// Its name on the command line.
    pub fn name(self) -> &'static str {
        match self {
            Self::HttpPort => "http-port",
            Self::HttpsPort => "https-port",
            Self::DatabasePort => "database-port",
            Self::Www => "www",
            Self::Domain => "domain",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|setting| setting.name() == name)
    }
}

/// The settings as the stack reads them now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Current {
    /// The section the ports belong to: `apache`, else `nginx` when only it
    /// is on.
    pub web: &'static str,
    pub http_port: u16,
    /// None: HTTPS is off.
    pub https_port: Option<u16>,
    pub database_port: u16,
    /// The sites folder as written in the settings (`www` by default).
    pub www: String,
    pub domain: String,
}

/// The web server section the ports are set in: Apache unless only Nginx
/// is on.
fn web_section(stack: &Stack) -> &'static str {
    if !stack.config.apache.enabled && stack.config.nginx.enabled {
        "nginx"
    } else {
        "apache"
    }
}

pub fn current(stack: &Stack) -> Current {
    let web = web_section(stack);
    let section = if web == "nginx" {
        (stack.config.nginx.port, stack.config.nginx.https())
    } else {
        (stack.config.apache.port, stack.config.apache.https())
    };
    Current {
        web,
        http_port: section.0,
        https_port: section.1,
        database_port: stack.config.database.port,
        www: stack.config.www.to_string_lossy().into_owned(),
        domain: stack.config.domain.clone(),
    }
}

/// The key a setting is written as, and the `ports()` label it owns.
fn place(
    setting: Setting,
    web: &'static str,
) -> (&'static [&'static str], &'static str, &'static str) {
    let web_section: &'static [&'static str] = if web == "nginx" {
        &["nginx"]
    } else {
        &["apache"]
    };
    match setting {
        Setting::HttpPort => (
            web_section,
            "port",
            if web == "nginx" {
                "[nginx] port"
            } else {
                "[apache] port"
            },
        ),
        Setting::HttpsPort => (
            web_section,
            "https_port",
            if web == "nginx" {
                "[nginx] https_port"
            } else {
                "[apache] https_port"
            },
        ),
        Setting::DatabasePort => (&["database"], "port", "[database] port"),
        Setting::Www => (&[], "www", ""),
        Setting::Domain => (&[], "domain", ""),
    }
}

/// Checks `value` for `setting` against the stack as it is, and writes it.
pub fn apply(root: &Path, stack: &Stack, setting: Setting, value: &str) -> Result<(), Problem> {
    let web = web_section(stack);
    let (section, key, owns) = place(setting, web);
    if setting == Setting::Www {
        let value = value.trim();
        if value.is_empty() {
            return Err(Problem::new("the sites folder cannot be empty"));
        }
        return set_setting(root, section, key, value);
    }
    if setting == Setting::Domain {
        let value = value.trim().trim_start_matches('.').to_ascii_lowercase();
        if !crate::sites::valid_domain(&value) {
            return Err(Problem::new(format!(
                ".{value} is not a local domain the stack can use. Use {}, a name under one \
                 of them (shop.test), or a name no public website can have (acme); real \
                 top-level domains such as .dev and .com, and .local, cannot be used",
                crate::sites::DOMAINS.map(|d| format!(".{d}")).join(", ")
            )));
        }
        return set_setting(root, section, key, &value);
    }
    let port: u16 = value
        .trim()
        .parse()
        .map_err(|_| Problem::new(format!("{value} is not a port (1 to 65535)")))?;
    let off_allowed = setting == Setting::HttpsPort;
    if port == 0 && !off_allowed {
        return Err(Problem::new("0 is not a port (1 to 65535)"));
    }
    if port != 0
        && let Some((_, label)) = stack
            .ports()
            .into_iter()
            .find(|&(used, label)| used == port && label != owns)
    {
        return Err(Problem::new(format!(
            "port {port} is already used by {label} in {CONFIG_FILE}"
        )));
    }
    set_number(root, section, key, i64::from(port))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stack::{CONFIG_FILE, SAMPLE_CONFIG};
    use std::fs;

    #[test]
    fn names_round_trip() {
        for setting in Setting::ALL {
            assert_eq!(Setting::parse(setting.name()), Some(setting));
        }
        assert_eq!(Setting::parse("port"), None);
    }

    #[test]
    fn ports_and_the_sites_folder_are_written_and_a_clash_is_refused() {
        let root = std::env::temp_dir().join(format!("haskone-settings-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(CONFIG_FILE), SAMPLE_CONFIG).unwrap();
        let load = || Stack::load(&root).unwrap();
        let before = current(&load());
        assert_eq!(before.web, "apache");
        apply(&root, &load(), Setting::HttpPort, "8080").unwrap();
        apply(&root, &load(), Setting::HttpsPort, "0").unwrap();
        apply(&root, &load(), Setting::DatabasePort, "3307").unwrap();
        apply(&root, &load(), Setting::Www, "sites").unwrap();
        apply(&root, &load(), Setting::Domain, ".Internal").unwrap();
        assert!(apply(&root, &load(), Setting::Domain, "com").is_err());
        let after = current(&load());
        assert_eq!(after.http_port, 8080);
        assert_eq!(after.https_port, None);
        assert_eq!(after.database_port, 3307);
        assert_eq!(after.www, "sites");
        assert_eq!(after.domain, "internal");
        // Setting a port to what it already is is not a clash with itself.
        apply(&root, &load(), Setting::HttpPort, "8080").unwrap();
        // The database's port for the web server is.
        assert!(apply(&root, &load(), Setting::HttpPort, "3307").is_err());
        assert!(apply(&root, &load(), Setting::DatabasePort, "0").is_err());
        assert!(apply(&root, &load(), Setting::DatabasePort, "70000").is_err());
        assert!(apply(&root, &load(), Setting::Www, " ").is_err());
        let text = fs::read_to_string(root.join(CONFIG_FILE)).unwrap();
        assert!(text.contains(" stack settings."), "comments kept");
        assert_eq!(current(&load()).http_port, 8080);
        fs::remove_dir_all(root).unwrap();
    }
}
