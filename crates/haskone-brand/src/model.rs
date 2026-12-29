//! The shape and rules of `brands/<brand>/brand.json`. The build script
//! includes this file to check a brand before generating its constants, and
//! the library exposes it so tests and tools apply the same rules.
//!
//! See docs/project/branding-and-theming.md.
use serde::Deserialize;

/// Default brand folder under `brands/`, used when `HASKONE_BRAND` is unset.
pub const DEFAULT_BRAND: &str = "haskone";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BrandFile {
    /// Free-form note for people editing the file; ignored.
    #[serde(rename = "$comment", default)]
    pub comment: Option<String>,
    pub product_name: String,
    pub short_name: String,
    /// What AI apps know the program by (its MCP server's name), and what
    /// the interface calls letting them ask it.
    pub ai_name: String,
    pub identifier: String,
    pub executable: String,
    pub publisher: String,
    pub copyright: String,
    pub tagline: String,
    pub description: String,
    /// Empty until the brand has a website.
    pub homepage: String,
    /// Empty until the brand has a public repository.
    pub repository: String,
    pub contact_email: String,
    pub upstream: Upstream,
    pub community: Vec<CommunityLink>,
    /// Sponsor ids shown on the website; the app does not use them.
    pub sponsors: Vec<String>,
    /// File name of the logo, inside the brand folder.
    pub logo: String,
    /// The logo's colours, which scripts/mark.mjs draws it in and the
    /// About page's dots light up in.
    pub logo_colors: LogoColors,
    pub updates: Updates,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Upstream {
    pub name: String,
    pub repository: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommunityLink {
    /// Stable id used by the interface (for example "discord").
    pub id: String,
    /// Shown as is, for example "Discord".
    pub title: String,
    pub url: String,
}

/// The logo's colours, each `#rrggbb`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LogoColors {
    /// The tile's flat colour (small icons) and its gradient, top to foot.
    pub tile: String,
    pub tile_top: String,
    pub tile_foot: String,
    /// The lit dots' gradient, top to foot, on the dark tile and dark pages.
    pub dots_top: String,
    pub dots_foot: String,
    /// The foot of the dots' gradient on light pages.
    pub dots_foot_light: String,
    /// The tile's gradient at dawn, at dusk and at night, for hask's face
    /// and the animated mark (icons keep the day's). A brand without them
    /// keeps its day gradient around the clock.
    #[serde(default)]
    pub dawn_top: Option<String>,
    #[serde(default)]
    pub dawn_foot: Option<String>,
    #[serde(default)]
    pub dusk_top: Option<String>,
    #[serde(default)]
    pub dusk_foot: Option<String>,
    #[serde(default)]
    pub night_top: Option<String>,
    #[serde(default)]
    pub night_foot: Option<String>,
}

impl LogoColors {
    /// Every colour with its field name, in the order above.
    pub fn all(&self) -> [(&'static str, &str); 6] {
        [
            ("tile", &self.tile),
            ("tileTop", &self.tile_top),
            ("tileFoot", &self.tile_foot),
            ("dotsTop", &self.dots_top),
            ("dotsFoot", &self.dots_foot),
            ("dotsFootLight", &self.dots_foot_light),
        ]
    }

    /// The gradients by time of day with their field names, the day's
    /// standing in for any left out.
    pub fn times(&self) -> [(&'static str, &str); 6] {
        fn or<'a>(color: &'a Option<String>, day: &'a str) -> &'a str {
            color.as_deref().unwrap_or(day)
        }
        let (top, foot) = (self.tile_top.as_str(), self.tile_foot.as_str());
        [
            ("dawnTop", or(&self.dawn_top, top)),
            ("dawnFoot", or(&self.dawn_foot, foot)),
            ("duskTop", or(&self.dusk_top, top)),
            ("duskFoot", or(&self.dusk_foot, foot)),
            ("nightTop", or(&self.night_top, top)),
            ("nightFoot", or(&self.night_foot, foot)),
        ]
    }
}

/// A `#rrggbb` colour as `0xrrggbb`.
pub fn hex_color(text: &str) -> Option<u32> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 {
        return None;
    }
    u32::from_str_radix(digits, 16).ok()
}

/// Where updates come from. The updater takes `feeds` and `downloads` (the
/// first of each is the official mirror) and the brand's `repository`; the
/// keys are still read from resources/app.json, which must match them.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Updates {
    pub feeds: Vec<String>,
    pub downloads: Vec<String>,
    pub pubkey: String,
    pub pq_pubkeys: Vec<String>,
    pub pq_required: bool,
}

/// A brand folder name: lowercase letters, digits and hyphens, so it cannot
/// leave `brands/`.
pub fn valid_brand_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('-')
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Reverse-DNS identifier; it names folders, mutexes and pipes, so it must
/// not escape the application directory: at most 128 bytes, two or more
/// dot-separated labels, each non-empty and made of ASCII letters, digits,
/// `-` and `_`. The app's own identifier check (argus-app) uses the same
/// rule, so a brand file accepted here is accepted there.
pub fn valid_identifier(identifier: &str) -> bool {
    fn label_ok(label: &str) -> bool {
        !label.is_empty()
            && label
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    }
    let mut labels = identifier.split('.');
    let first = labels.next().is_some_and(label_ok);
    let mut more = 0;
    let rest = labels.all(|label| {
        more += 1;
        label_ok(label)
    });
    identifier.len() <= 128 && first && rest && more > 0
}

fn valid_executable(name: &str) -> bool {
    const RESERVED: [&str; 4] = ["con", "nul", "aux", "prn"];
    !name.is_empty()
        && name.len() <= 64
        && !RESERVED.contains(&name)
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_".contains(&b))
}

/// The product's name reduced to ASCII letters and digits ("haskone"): the
/// base of service, pipe, folder and window-class names. Empty when the name
/// has none, which `problems` reports.
pub fn token(product_name: &str) -> String {
    product_name
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

fn https(url: &str) -> bool {
    url.strip_prefix("https://")
        .is_some_and(|rest| !rest.is_empty() && !rest.contains(char::is_whitespace))
}

impl BrandFile {
    /// Every problem with the brand, so one edit can fix them all.
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut text = |field: &str, value: &str, max: usize| {
            if value.trim().is_empty() {
                out.push(format!("{field} is empty"));
            } else if value.chars().count() > max {
                out.push(format!("{field} is longer than {max} characters"));
            } else if value.chars().any(char::is_control) {
                out.push(format!("{field} contains a control character"));
            } else if value.trim() != value {
                out.push(format!("{field} has leading or trailing spaces"));
            }
        };
        text("productName", &self.product_name, 64);
        text("shortName", &self.short_name, 32);
        text("publisher", &self.publisher, 128);
        text("copyright", &self.copyright, 256);
        text("tagline", &self.tagline, 200);
        text("description", &self.description, 1000);
        text("upstream.name", &self.upstream.name, 64);
        if !token(&self.product_name).starts_with(|c: char| c.is_ascii_alphabetic()) {
            out.push("productName must start with an ASCII letter: it names the service, pipes and folders".into());
        }
        if !valid_identifier(&self.identifier) {
            out.push(format!(
                "identifier {:?} is not a reverse-DNS name",
                self.identifier
            ));
        }
        if !valid_executable(&self.executable) {
            out.push(format!(
                "executable {:?} must use lowercase letters, digits, - and _",
                self.executable
            ));
        }
        for (field, url) in [
            ("homepage", &self.homepage),
            ("repository", &self.repository),
        ] {
            if !url.is_empty() && !https(url) {
                out.push(format!("{field} must be empty or an https:// address"));
            }
        }
        if !valid_executable(&self.ai_name) {
            out.push(format!(
                "aiName {:?} must use lowercase letters, digits, - and _",
                self.ai_name
            ));
        }
        if !https(&self.upstream.repository) {
            out.push("upstream.repository must be an https:// address".into());
        }
        if !self.contact_email.is_empty()
            && (self.contact_email.contains(char::is_whitespace)
                || self.contact_email.split('@').count() != 2)
        {
            out.push("contactEmail must be empty or an email address".into());
        }
        let mut ids = Vec::new();
        for (i, link) in self.community.iter().enumerate() {
            if !valid_executable(&link.id) {
                out.push(format!(
                    "community[{i}].id must use lowercase letters, digits, - and _"
                ));
            } else if ids.contains(&&link.id) {
                out.push(format!("community[{i}].id {:?} is repeated", link.id));
            }
            ids.push(&link.id);
            if link.title.trim().is_empty() || link.title.chars().any(char::is_control) {
                out.push(format!(
                    "community[{i}].title is empty or has a control character"
                ));
            }
            if !https(&link.url) {
                out.push(format!("community[{i}].url must be an https:// address"));
            }
        }
        if self.logo.is_empty()
            || self.logo.contains(['/', '\\', ':'])
            || self.logo.starts_with('.')
        {
            out.push("logo must be a file name inside the brand folder".into());
        }
        for (field, color) in self
            .logo_colors
            .all()
            .into_iter()
            .chain(self.logo_colors.times())
        {
            if hex_color(color).is_none() {
                out.push(format!("logoColors.{field} must be a #rrggbb colour"));
            }
        }
        for (i, url) in self
            .updates
            .feeds
            .iter()
            .chain(&self.updates.downloads)
            .enumerate()
        {
            if !https(url) {
                out.push(format!("updates address {i} must be an https:// address"));
            }
        }
        // Releases are looked up in the brand's own repository: a key with
        // nowhere to look would turn checks on against no source.
        if !self.updates.pubkey.is_empty() && self.repository.is_empty() {
            out.push("updates.pubkey needs repository, where releases are published".into());
        }
        if self.updates.pq_required && self.updates.pq_pubkeys.is_empty() {
            out.push("updates.pqRequired needs at least one key in updates.pqPubkeys".into());
        }
        out
    }
}

#[cfg(test)]
mod identifier_tests {
    use super::valid_identifier;

    #[test]
    fn accepts_reverse_dns_identifiers() {
        assert!(valid_identifier("one.hask.app"));
        assert!(valid_identifier("a.b"));
        assert!(valid_identifier("Contoso.dev-tools.test_1"));
        assert!(valid_identifier(&format!("a.{}", "b".repeat(126))));
    }

    #[test]
    fn refuses_what_could_escape_or_collide() {
        assert!(!valid_identifier("haskone"));
        assert!(!valid_identifier(""));
        assert!(!valid_identifier("."));
        assert!(!valid_identifier("a..b"));
        assert!(!valid_identifier(".a.b"));
        assert!(!valid_identifier("a.b."));
        assert!(!valid_identifier(r"a.b\c"));
        assert!(!valid_identifier("a/b.c"));
        assert!(!valid_identifier("a.b c"));
        assert!(!valid_identifier("ä.b"));
        assert!(!valid_identifier(&format!("a.{}", "b".repeat(127))));
    }
}
