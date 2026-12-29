//! Sites: every folder in `www/` becomes a site with its own addresses
//! (docs/project/phase-1-plan.md, section 6).
//!
//! A folder `hello` answers at `hello.test` (or the stack's other local
//! domain, [`DOMAINS`]) and `hello.localhost`, and at any
//! subdomain of either. Browsers send `*.localhost` to this machine without
//! any setup; `.test` names need hosts-file entries (see [`crate::hosts`]),
//! which cannot hold wildcards, so only `hello.test` itself is listed there.

use std::fs;
use std::path::{Path, PathBuf};

/// The local domains a stack can give its sites besides `.localhost`, set as
/// `domain` in `haskone.toml`: names reserved for private use, which no
/// public website can have, so the hosts file and the certificate authority
/// can never stand in for a real site. `.local` is left out (it belongs to
/// multicast DNS), as are real top-level domains such as `.dev`.
pub const DOMAINS: [&str; 3] = ["test", "internal", "home.arpa"];

/// The domain a stack uses unless its settings name another.
pub const DEFAULT_DOMAIN: &str = "test";

/// The suffix that needs no setup: browsers send `*.localhost` here.
pub const LOCALHOST: &str = "localhost";

/// The top-level domains delegated in the public DNS, from IANA
/// (<https://data.iana.org/TLD/tlds-alpha-by-domain.txt>; a comment line,
/// then one name a line in capitals).
const PUBLIC_TLDS: &str = include_str!("tlds.txt");

/// Endings a custom domain cannot have although they are not delegated:
/// multicast DNS, the loopback names (already given), Tor, and the
/// infrastructure and example names, which software treats specially.
const SPECIAL: [&str; 6] = ["local", "localhost", "onion", "arpa", "example", "invalid"];

/// Whether `domain` is one a stack can use: one of [`DOMAINS`], a name
/// under one of them (`acme.test`), or a custom name of up to three labels
/// whose last label no public website can have, so the hosts file and the
/// certificate authority never stand in for a real site: not a delegated
/// top-level domain (`.dev`, `.app`, `.com`), nor one of [`SPECIAL`].
pub fn valid_domain(domain: &str) -> bool {
    let labels: Vec<&str> = domain.split('.').collect();
    let label_ok = |label: &&str| {
        (1..=63).contains(&label.len())
            && label
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            && !label.starts_with('-')
            && !label.ends_with('-')
    };
    if domain.len() > 100 || labels.len() > 3 || !labels.iter().all(label_ok) {
        return false;
    }
    if DOMAINS
        .iter()
        .any(|d| domain == *d || domain.ends_with(&format!(".{d}")))
    {
        return true;
    }
    let Some(last) = labels.last() else {
        return false;
    };
    !last.bytes().all(|b| b.is_ascii_digit())
        && !SPECIAL.contains(last)
        && !PUBLIC_TLDS
            .lines()
            .filter(|line| !line.starts_with('#'))
            .any(|tld| tld.trim().eq_ignore_ascii_case(last))
}

/// Whether `domain` is a custom one rather than one of [`DOMAINS`].
pub fn custom_domain(domain: &str) -> bool {
    !DOMAINS.contains(&domain)
}

/// The base address of a host for one scheme, with the port when it is not
/// the usual one: `https://hello.test/`, `http://hello.localhost:8080/`.
pub fn address(scheme: &str, host: &str, port: u16) -> String {
    let usual = (scheme == "http" && port == 80) || (scheme == "https" && port == 443);
    if usual {
        format!("{scheme}://{host}/")
    } else {
        format!("{scheme}://{host}:{port}/")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// The folder name in lowercase, which is also the first label of its addresses.
    pub name: String,
    pub folder: PathBuf,
    /// The document root: `public/` or `web/` when the site has one
    /// (Laravel, Symfony, Craft), else the folder itself.
    pub root: PathBuf,
}

impl Site {
    /// Every name the web server answers to for this site under the
    /// stack's local `domain`, the main one first.
    pub fn server_names(&self, domain: &str) -> Vec<String> {
        [domain, LOCALHOST]
            .iter()
            .flat_map(|suffix| {
                [
                    format!("{}.{suffix}", self.name),
                    format!("*.{}.{suffix}", self.name),
                ]
            })
            .collect()
    }

    /// The names that need a hosts-file entry to resolve.
    pub fn host_names(&self, domain: &str) -> Vec<String> {
        vec![format!("{}.{domain}", self.name)]
    }
}

/// A folder in `www/` that cannot be a site, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub folder: String,
    pub reason: &'static str,
}

/// Lists the sites in `www`, sorted by name.
pub fn discover(www: &Path) -> (Vec<Site>, Vec<Skipped>) {
    let mut sites = Vec::new();
    let mut skipped = Vec::new();
    let Ok(entries) = fs::read_dir(www) else {
        return (sites, skipped);
    };
    for entry in entries.filter_map(Result::ok) {
        if !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let folder_name = entry.file_name().to_string_lossy().into_owned();
        if folder_name.starts_with('.') {
            continue;
        }
        let name = folder_name.to_ascii_lowercase();
        if let Err(reason) = check_label(&name) {
            skipped.push(Skipped {
                folder: folder_name,
                reason,
            });
            continue;
        }
        if sites.iter().any(|s: &Site| s.name == name) {
            skipped.push(Skipped {
                folder: folder_name,
                reason: "another folder has the same name in different letter case",
            });
            continue;
        }
        let folder = entry.path();
        let root = ["public", "web"]
            .iter()
            .map(|sub| folder.join(sub))
            .find(|dir| dir.is_dir())
            .unwrap_or_else(|| folder.clone());
        sites.push(Site { name, folder, root });
    }
    sites.sort_by(|a, b| a.name.cmp(&b.name));
    (sites, skipped)
}

/// Whether `name` can be the first label of a host name.
fn check_label(name: &str) -> Result<(), &'static str> {
    if name.is_empty() || name.len() > 63 {
        return Err("a site name has 1 to 63 characters");
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err("a site name has only letters, digits and hyphens");
    }
    if name.starts_with('-') || name.ends_with('-') {
        return Err("a site name does not start or end with a hyphen");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_sites_and_their_document_roots() {
        let www = std::env::temp_dir().join(format!("haskone-sites-{}", std::process::id()));
        let _ = fs::remove_dir_all(&www);
        for dir in [
            "hello",
            "Shop/public",
            "craft/web",
            "my_site",
            ".git",
            "-bad",
        ] {
            fs::create_dir_all(www.join(dir)).unwrap();
        }
        fs::write(www.join("index.php"), "").unwrap();
        let (sites, skipped) = discover(&www);
        let names: Vec<&str> = sites.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["craft", "hello", "shop"]);
        assert_eq!(sites[0].root, www.join("craft").join("web"));
        assert_eq!(sites[1].root, www.join("hello"));
        assert_eq!(sites[2].root, www.join("Shop").join("public"));
        let skipped: Vec<&str> = skipped.iter().map(|s| s.folder.as_str()).collect();
        assert_eq!(skipped.len(), 2);
        assert!(skipped.contains(&"my_site") && skipped.contains(&"-bad"));
        fs::remove_dir_all(www).unwrap();
    }

    #[test]
    fn names_cover_both_suffixes_and_subdomains() {
        let site = Site {
            name: "hello".into(),
            folder: "x".into(),
            root: "x".into(),
        };
        assert_eq!(
            site.server_names("test"),
            [
                "hello.test",
                "*.hello.test",
                "hello.localhost",
                "*.hello.localhost"
            ]
        );
        assert_eq!(site.host_names("test"), ["hello.test"]);
        assert_eq!(site.server_names("home.arpa")[1], "*.hello.home.arpa");
        assert_eq!(site.host_names("internal"), ["hello.internal"]);
        assert!(super::valid_domain("internal"));
        assert!(!super::valid_domain("com") && !super::valid_domain("local"));
    }

    #[test]
    fn a_custom_domain_is_one_no_public_website_can_have() {
        use super::{custom_domain, valid_domain};
        for good in [
            "test",
            "home.arpa",
            "acme.test",
            "dev.internal",
            "hask",
            "lan",
            "corp",
        ] {
            assert!(valid_domain(good), "{good}");
        }
        for bad in [
            "dev",
            "app",
            "com",
            "acme.dev",
            "box",
            "local",
            "localhost",
            "onion",
            "x.arpa",
            "example",
            "",
            ".test",
            "a..test",
            "Test",
            "-x",
            "x-",
            "a.b.c.test",
            "123",
            "a_b",
            "über",
        ] {
            assert!(!valid_domain(bad), "{bad}");
        }
        assert!(!custom_domain("internal") && custom_domain("acme.test") && custom_domain("hask"));
    }
}
