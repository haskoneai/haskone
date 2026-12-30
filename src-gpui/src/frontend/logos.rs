//! The logos of the servers, frameworks and AI tools the app names: single
//! colour marks from Simple Icons (`resources/logos/`, sources and terms in
//! its README.md), drawn as tinted icons in each brand's colour. A colour too
//! close to the card behind it (black or navy on the dark theme, yellow on
//! the light one) keeps its hue and is made lighter or darker until it
//! stands out (`legible`).

use gpui_kit::component::Icon;
use gpui_kit::*;

use super::theme::Palette;
use haskone_core::ai_logos::Logo;

/// Every logo: the ones here and those of the AI models and services, which
/// the web dashboard shows too.
fn all() -> impl Iterator<Item = &'static Logo> {
    OWN.iter().chain(haskone_core::ai_logos::LOGOS)
}

/// Each logo's name (its file in `resources/logos/`), its file and its
/// brand colour.
macro_rules! logos {
    ($($name:literal => $color:literal,)*) => {
        const OWN: &[Logo] = &[
            $(($name, include_str!(concat!("../../../resources/logos/", $name, ".svg")), $color),)*
        ];
    };
}
logos! {
    "apache" => 0x7C297D,
    "astro" => 0xBC52EE,
    "codeigniter" => 0xEF4223,
    "composer" => 0x885630,
    "drupal" => 0x0678BE,
    "html5" => 0xE34F26,
    "laravel" => 0xFF2D20,
    "mariadb" => 0x003545,
    "mysql" => 0x4479A1,
    "nextdotjs" => 0x000000,
    "nginx" => 0x009639,
    "nodedotjs" => 0x5FA04E,
    "notepadplusplus" => 0x90E59A,
    "nuxt" => 0x00DC82,
    "php" => 0x777BB4,
    "phpmyadmin" => 0x6C78AF,
    "phpstorm" => 0x000000,
    "python" => 0x3776AB,
    "sublimetext" => 0xFF9800,
    "symfony" => 0x000000,
    "vite" => 0x9135FF,
    "vscodium" => 0x2F80ED,
    "windsurf" => 0x0B100F,
    "wordpress" => 0x21759B,
    "zedindustries" => 0x084CCF,
}

/// Where the asset source serves logo `name`.
fn path(name: &str) -> String {
    format!("logos/{name}.svg")
}

/// The file the asset source serves at `path` (`logos/<name>.svg`).
pub fn svg(path: &str) -> Option<&'static [u8]> {
    let name = path.strip_prefix("logos/")?.strip_suffix(".svg")?;
    all()
        .find(|(n, _, _)| *n == name)
        .map(|(_, svg, _)| svg.as_bytes())
}

/// The asset paths of every logo, for the asset source's listing.
pub fn paths() -> impl Iterator<Item = String> {
    all().map(|(name, _, _)| path(name))
}

/// Logo `name` at the cards' 20 px in its brand colour, or none for a name
/// without a logo.
pub fn logo(name: &str, p: &Palette) -> Option<Icon> {
    let (_, _, color) = all().find(|(n, _, _)| *n == name)?;
    let color = legible(rgb(*color).into(), p.dark);
    Some(
        Icon::empty()
            .path(path(name))
            .size(px(20.))
            .text_color(color),
    )
}

/// The least contrast a logo keeps with its card: WCAG's for graphics.
const LEAST: f32 = 3.;

/// `brand`, or as near it in lightness as stands out on a card of the
/// theme. The cards are translucent over the window's backdrop, so the
/// comparison is with an opaque colour close to how they look.
fn legible(brand: Hsla, dark: bool) -> Hsla {
    let card: Hsla = rgb(if dark { 0x2b2b2b } else { 0xfbfbfb }).into();
    let mut color = brand;
    while contrast(color, card) < LEAST && (0.0..=1.0).contains(&color.l) {
        color.l += if dark { 0.04 } else { -0.04 };
    }
    color.l = color.l.clamp(0., 1.);
    color
}

/// The WCAG contrast ratio of two colours.
fn contrast(a: Hsla, b: Hsla) -> f32 {
    let luminance = |c: Hsla| {
        let c = Rgba::from(c);
        let linear = |v: f32| {
            if v <= 0.039_28 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
    };
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The logo of a stack server, by the name the supervisor gives it
/// (`php-8.4-1`, `apache`, `nginx`, `database`); `database` is the stack's
/// own database server (`mariadb` or `mysql`). Workers have none.
pub fn for_server(name: &str, database: &str) -> Option<&'static str> {
    match name {
        "apache" => Some("apache"),
        "nginx" => Some("nginx"),
        "database" => match database {
            "mariadb" => Some("mariadb"),
            "mysql" => Some("mysql"),
            _ => None,
        },
        name if name.starts_with("php") => Some("php"),
        // Node apps the stack runs (`app-<site>`).
        name if name.starts_with("app-") => Some("nodedotjs"),
        _ => None,
    }
}

/// The logo of a catalog service, by its id (`apache`, `node`, `mysql`):
/// the id itself, except where Simple Icons names the brand differently.
pub fn for_service(id: &str) -> &str {
    match id {
        "node" => "nodedotjs",
        other => other,
    }
}

/// The logo of a code editor, by its id (`haskone_core::editors`): none
/// for VS Code, whose logo Simple Icons no longer has, haskone Studio
/// (the app's own mark) and editors set only in `haskone.toml`.
pub fn for_editor(id: &str) -> Option<&'static str> {
    match id {
        "cursor" => Some("cursor"),
        "windsurf" => Some("windsurf"),
        "vscodium" => Some("vscodium"),
        "zed" => Some("zedindustries"),
        "phpstorm" => Some("phpstorm"),
        "sublime" => Some("sublimetext"),
        "notepadplusplus" => Some("notepadplusplus"),
        _ => None,
    }
}

/// Full-colour pictures for brands Simple Icons does not have, taken from
/// the program's own icon (`resources/logos/<name>.png`, 64 px). They are
/// drawn as they are, on both themes.
const PICTURES: &[(&str, &[u8])] = &[(
    "antigravity",
    include_bytes!("../../../resources/logos/antigravity.png"),
)];

/// A code editor's full-colour picture, for one without a single-colour
/// logo (`for_editor`).
pub fn picture_for_editor(id: &str) -> Option<&'static str> {
    PICTURES
        .iter()
        .find(|(name, _)| *name == id)
        .map(|(name, _)| *name)
}

/// A picture by name, decoded once and kept for the app's lifetime (the
/// set is a few small icons).
pub fn picture(name: &str) -> Option<std::sync::Arc<Image>> {
    use std::{cell::RefCell, collections::HashMap, sync::Arc};
    thread_local! {
        static DECODED: RefCell<HashMap<&'static str, Arc<Image>>> = RefCell::default();
    }
    let (name, bytes) = PICTURES.iter().find(|(n, _)| *n == name)?;
    Some(DECODED.with_borrow_mut(|decoded| {
        decoded
            .entry(name)
            .or_insert_with(|| Arc::new(Image::from_bytes(ImageFormat::Png, bytes.to_vec())))
            .clone()
    }))
}

/// The logo of an AI client or provider, from the name it gives itself
/// (an MCP client's `clientInfo.name`, a provider's name): none for one
/// without a logo here.
pub fn for_ai(name: &str) -> Option<&'static str> {
    haskone_core::ai_logos::of_service(name)
}

#[cfg(test)]
mod tests {
    use super::{
        LEAST, PICTURES, all, contrast, for_ai, for_editor, for_server, for_service, legible,
        picture_for_editor, svg,
    };
    use gpui_kit::{Hsla, rgb};

    #[test]
    fn every_logo_is_a_plain_svg_served_at_its_path() {
        for (name, text, _) in all() {
            assert!(text.starts_with("<svg"), "{name}");
            assert!(
                !text.contains("<script") && !text.contains("href"),
                "{name}"
            );
            assert_eq!(svg(&format!("logos/{name}.svg")), Some(text.as_bytes()));
        }
        assert_eq!(svg("logos/none.svg"), None);
    }

    #[test]
    fn names_servers_and_ai_tools_by_their_logo() {
        assert_eq!(for_server("php-8.4-1", ""), Some("php"));
        assert_eq!(for_server("database", "mariadb"), Some("mariadb"));
        assert_eq!(for_server("database", ""), None);
        assert_eq!(for_service("node"), "nodedotjs");
        assert_eq!(for_service("mysql"), "mysql");
        for id in [
            "apache",
            "nginx",
            "php",
            "mariadb",
            "mysql",
            "node",
            "phpmyadmin",
            "composer",
        ] {
            assert!(all().any(|(name, _, _)| *name == for_service(id)), "{id}");
        }
        assert_eq!(for_server("worker-queue", ""), None);
        assert_eq!(for_ai("claude-code"), Some("claude"));
        assert_eq!(for_ai("Cursor"), Some("cursor"));
        assert_eq!(for_ai("some-client"), None);
        for editor in [
            "cursor",
            "windsurf",
            "vscodium",
            "zed",
            "phpstorm",
            "sublime",
            "notepadplusplus",
        ] {
            let logo = for_editor(editor).unwrap();
            assert!(all().any(|(n, _, _)| *n == logo), "{editor}");
        }
        assert_eq!(for_editor("vscode"), None);
        assert_eq!(picture_for_editor("antigravity"), Some("antigravity"));
        assert_eq!(picture_for_editor("vscode"), None);
        for (name, bytes) in PICTURES {
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "{name}");
        }
        for (logo, _, _) in all() {
            assert!(svg(&format!("logos/{logo}.svg")).is_some());
        }
    }

    #[test]
    fn every_logo_stands_out_on_both_themes_and_keeps_its_hue() {
        for dark in [false, true] {
            let card: Hsla = rgb(if dark { 0x2b2b2b } else { 0xfbfbfb }).into();
            for (name, _, color) in all() {
                let brand: Hsla = rgb(*color).into();
                let shown = legible(brand, dark);
                assert!(contrast(shown, card) >= LEAST, "{name} on dark: {dark}");
                assert_eq!(shown.h, brand.h, "{name}");
            }
        }
        // A colour that stands out already is left as it is.
        let php: Hsla = rgb(0x777BB4).into();
        assert_eq!(legible(php, false), php);
    }
}
