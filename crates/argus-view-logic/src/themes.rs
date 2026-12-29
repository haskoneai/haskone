//! User themes: JSON files in the `themes` folder beside the settings, laid
//! over the built-in theme (`resources/theme.json`).
//!
//! A theme holds only looks, and only values the interface can use safely:
//! colours it can parse, sizes within limits and text that stays readable.
//! Anything else is skipped and reported, never applied; a theme may set as
//! few values as it likes, the rest come from the built-in theme. See
//! docs/project/branding-and-theming.md.
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The folder in the settings directory that holds user themes.
pub const FOLDER: &str = "themes";
/// The `themeFile` preference: the id of the theme in use, absent for the
/// built-in one.
pub const PREFERENCE: &str = "themeFile";
/// Larger files are refused unread: a theme is a few kilobytes.
pub const MAX_BYTES: u64 = 256 * 1024;
/// WCAG AA for body text.
pub const MIN_CONTRAST: f32 = 4.5;

/// Keys a theme may carry for people, not for the interface.
const METADATA: [&str; 3] = ["name", "description", "$comment"];
/// Palette entries that are not colours: their own parsers expect the
/// built-in values' forms, so a theme cannot change them.
const NOT_COLORS: [&str; 4] = ["heat-rgb", "ease-out", "t-med", "t-slow"];
/// Pairs of palette entries whose contrast keeps text readable: text over
/// the window, over a card (`layer`, translucent, over the window) and over
/// the accent.
const CONTRAST: [(&str, &str); 3] = [
    ("ink", "window-bg"),
    ("ink", "layer"),
    ("on-accent", "accent"),
];

/// A theme the folder holds: `id` is its file name without `.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    /// The theme's `name`, or its id when it has none.
    pub name: String,
}

/// Why part of a theme, or all of it, was not applied.
#[derive(Debug, Clone, PartialEq)]
pub enum Problem {
    /// The file could not be read or is not JSON; the built-in theme is in use.
    Unreadable,
    /// Larger than `MAX_BYTES`; not read.
    TooLarge,
    /// The file holds something other than a JSON object.
    NotObject,
    /// A key the built-in theme does not have (a misspelling or a newer key).
    Unknown(String),
    /// A key a theme cannot change.
    NotThemeable(String),
    /// A value of the wrong form or outside its limits.
    Invalid(String),
    /// The `light` or `dark` colours left text unreadable; that mode keeps the
    /// built-in colours.
    Contrast { mode: &'static str, ratio: f32 },
}

impl Problem {
    /// The key it concerns, if any, as a dotted path (`layout.unit`).
    pub fn key(&self) -> Option<&str> {
        match self {
            Problem::Unknown(key) | Problem::NotThemeable(key) | Problem::Invalid(key) => Some(key),
            _ => None,
        }
    }
}

/// The theme in effect and what was skipped on the way.
#[derive(Debug, Clone)]
pub struct Applied {
    pub value: Value,
    pub problems: Vec<Problem>,
}

/// A theme id names a file directly in the folder: no separators, no
/// leading dot, a modest length.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.chars().count() <= 64
        && !id.starts_with('.')
        && !id.ends_with([' ', '.'])
        && id
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' ' | '.'))
}

/// The file of theme `id` in `dir`, when the id is valid.
pub fn path(dir: &Path, id: &str) -> Option<PathBuf> {
    valid_id(id).then(|| dir.join(format!("{id}.json")))
}

/// The themes in `dir`, by name. A missing folder has none.
pub fn list(dir: &Path) -> Vec<Entry> {
    let Ok(files) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut entries: Vec<Entry> = files
        .filter_map(Result::ok)
        .filter_map(|file| {
            let path = file.path();
            if !path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("json"))
            {
                return None;
            }
            let id = path.file_stem()?.to_str()?.to_owned();
            if !valid_id(&id) || !file.file_type().ok()?.is_file() {
                return None;
            }
            let name = read(&path)
                .ok()
                .and_then(|theme| {
                    theme["name"]
                        .as_str()
                        .map(str::trim)
                        .filter(|name| !name.is_empty() && name.chars().count() <= 64)
                        .filter(|name| !name.chars().any(char::is_control))
                        .map(str::to_owned)
                })
                .unwrap_or_else(|| id.clone());
            Some(Entry { id, name })
        })
        .collect();
    entries.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    entries
}

/// A theme file's JSON, refusing files larger than `MAX_BYTES`.
pub fn read(path: &Path) -> Result<Value, Problem> {
    let size = std::fs::metadata(path)
        .map_err(|_| Problem::Unreadable)?
        .len();
    if size > MAX_BYTES {
        return Err(Problem::TooLarge);
    }
    let text = std::fs::read(path).map_err(|_| Problem::Unreadable)?;
    serde_json::from_slice(&text).map_err(|_| Problem::Unreadable)
}

/// Reads theme `id` from `dir` and lays it over `base`; a theme that cannot
/// be read leaves `base` with the reason.
pub fn load(base: &Value, dir: &Path, id: &str) -> Applied {
    let read = path(dir, id)
        .ok_or(Problem::Unreadable)
        .and_then(|p| read(&p));
    match read {
        Ok(theme) => apply(base, &theme),
        Err(problem) => Applied {
            value: base.clone(),
            problems: vec![problem],
        },
    }
}

/// `theme` laid over `base`: each accepted value replaces the built-in one.
pub fn apply(base: &Value, theme: &Value) -> Applied {
    let mut value = base.clone();
    let mut problems = Vec::new();
    let Some(theme) = theme.as_object() else {
        return Applied {
            value,
            problems: vec![Problem::NotObject],
        };
    };
    for (key, given) in theme {
        if METADATA.contains(&key.as_str()) {
            continue;
        }
        match key.as_str() {
            "lineHeight" => number(&mut value, &mut problems, &[key], given, 1.0..=2.0, false),
            "layout" => each(
                given,
                key,
                &mut problems,
                |name, given, problems| match base["layout"][name].as_f64() {
                    Some(built_in) if built_in > 0.0 => number(
                        &mut value,
                        problems,
                        &["layout", name],
                        given,
                        built_in / 2.0..=built_in * 2.0,
                        built_in.fract() == 0.0,
                    ),
                    Some(_) => problems.push(Problem::NotThemeable(format!("layout.{name}"))),
                    None => problems.push(Problem::Unknown(format!("layout.{name}"))),
                },
            ),
            "fonts" => each(given, key, &mut problems, |name, given, problems| {
                if base["fonts"].get(name).is_none() {
                    problems.push(Problem::Unknown(format!("fonts.{name}")));
                } else if families(given) {
                    value["fonts"][name] = given.clone();
                } else {
                    problems.push(Problem::Invalid(format!("fonts.{name}")));
                }
            }),
            "light" | "dark" => each(given, key, &mut problems, |name, given, problems| {
                let path = format!("{key}.{name}");
                if base["light"].get(name).is_none() && base["dark"].get(name).is_none() {
                    problems.push(Problem::Unknown(path));
                } else if NOT_COLORS.contains(&name) {
                    problems.push(Problem::NotThemeable(path));
                } else if given.as_str().and_then(color).is_some() {
                    value[key.as_str()][name] = given.clone();
                } else {
                    problems.push(Problem::Invalid(path));
                }
            }),
            _ if base.get(key).is_some() => problems.push(Problem::NotThemeable(key.clone())),
            _ => problems.push(Problem::Unknown(key.clone())),
        }
    }
    // Colours that leave text unreadable give way to the built-in ones.
    for mode in ["light", "dark"] {
        if theme.contains_key(mode)
            && let Some(ratio) = worst_contrast(&value, mode)
            && ratio < MIN_CONTRAST
        {
            value[mode] = base[mode].clone();
            problems.push(Problem::Contrast { mode, ratio });
        }
    }
    Applied { value, problems }
}

/// Calls `check` for each entry of the object `given`; anything else is an
/// invalid value for `key`.
fn each(
    given: &Value,
    key: &str,
    problems: &mut Vec<Problem>,
    mut check: impl FnMut(&str, &Value, &mut Vec<Problem>),
) {
    match given.as_object() {
        Some(entries) => {
            for (name, given) in entries {
                check(name, given, problems);
            }
        }
        None => problems.push(Problem::Invalid(key.to_owned())),
    }
}

fn number(
    value: &mut Value,
    problems: &mut Vec<Problem>,
    path: &[&str],
    given: &Value,
    range: std::ops::RangeInclusive<f64>,
    whole: bool,
) {
    let ok = given
        .as_f64()
        .is_some_and(|n| n.is_finite() && range.contains(&n) && (!whole || n.fract() == 0.0));
    if !ok {
        problems.push(Problem::Invalid(path.join(".")));
        return;
    }
    let mut slot = value;
    for part in path {
        slot = &mut slot[*part];
    }
    *slot = given.clone();
}

/// A list of 1 to 12 family names, each a plain name (no paths).
fn families(given: &Value) -> bool {
    given.as_array().is_some_and(|list| {
        (1..=12).contains(&list.len())
            && list.iter().all(|family| {
                family.as_str().is_some_and(|name| {
                    let name = name.trim();
                    !name.is_empty()
                        && name.chars().count() <= 64
                        && !name
                            .chars()
                            .any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'))
                })
            })
    })
}

/// Red, green, blue in 0–1 and alpha, from the two forms the interface's
/// colour parser accepts: `#RRGGBB` and `rgb(R G B)` or `rgb(R G B / A)`.
pub fn color(css: &str) -> Option<[f32; 4]> {
    if let Some(hex) = css.strip_prefix('#') {
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let n = u32::from_str_radix(hex, 16).ok()?;
        let channel = |shift: u32| ((n >> shift) & 0xff) as f32 / 255.0;
        return Some([channel(16), channel(8), channel(0), 1.0]);
    }
    let inner = css.strip_prefix("rgb(")?.strip_suffix(')')?;
    let (channels, alpha) = match inner.split_once('/') {
        Some((channels, alpha)) => (channels, Some(alpha.trim())),
        None => (inner, None),
    };
    let channels: Vec<f32> = channels
        .split_whitespace()
        .map(|part| {
            part.parse::<f32>()
                .ok()
                .filter(|n| (0.0..=255.0).contains(n))
        })
        .collect::<Option<_>>()?;
    if channels.len() != 3 {
        return None;
    }
    let alpha = match alpha {
        Some(alpha) => alpha
            .parse::<f32>()
            .ok()
            .filter(|a| (0.0..=1.0).contains(a))?,
        None => 1.0,
    };
    Some([
        channels[0] / 255.0,
        channels[1] / 255.0,
        channels[2] / 255.0,
        alpha,
    ])
}

/// A palette entry of `mode`, falling back to the light one as the
/// interface does.
fn entry(theme: &Value, mode: &str, name: &str) -> Option<[f32; 4]> {
    theme[mode][name]
        .as_str()
        .or_else(|| theme["light"][name].as_str())
        .and_then(color)
}

fn over(top: [f32; 4], under: [f32; 3]) -> [f32; 3] {
    let a = top[3];
    [0, 1, 2].map(|i| top[i] * a + under[i] * (1.0 - a))
}

fn luminance(rgb: [f32; 3]) -> f32 {
    let linear = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(rgb[0]) + 0.7152 * linear(rgb[1]) + 0.0722 * linear(rgb[2])
}

/// WCAG contrast ratio of two opaque colours.
pub fn contrast(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The lowest contrast among the text pairs of `mode`; the window background
/// is taken as drawn over white in light mode and black in dark mode.
fn worst_contrast(theme: &Value, mode: &str) -> Option<f32> {
    let ground = if mode == "dark" { [0.0; 3] } else { [1.0; 3] };
    let window = over(entry(theme, mode, "window-bg")?, ground);
    CONTRAST
        .iter()
        .map(|&(text, back)| {
            let back = over(entry(theme, mode, back)?, window);
            Some(contrast(over(entry(theme, mode, text)?, back), back))
        })
        .collect::<Option<Vec<f32>>>()
        .map(|ratios| ratios.into_iter().fold(f32::INFINITY, f32::min))
}

/// A modification stamp for live reloading: changes when the file is
/// written, replaced or removed.
pub fn stamp(path: &Path) -> Option<(std::time::SystemTime, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn base() -> Value {
        serde_json::from_str(include_str!("../../../resources/theme.json")).unwrap()
    }

    #[test]
    fn the_built_in_theme_is_readable_and_unchanged_by_an_empty_theme() {
        let base = base();
        for mode in ["light", "dark"] {
            let ratio = worst_contrast(&base, mode).expect("built-in pairs parse");
            assert!(ratio >= MIN_CONTRAST, "{mode}: {ratio}");
        }
        let applied = apply(&base, &json!({ "name": "Empty" }));
        assert!(applied.problems.is_empty(), "{:?}", applied.problems);
        assert_eq!(applied.value, base);
        // Every built-in colour parses with the same rules a theme meets.
        for mode in ["light", "dark"] {
            for (name, value) in base[mode].as_object().unwrap() {
                if !NOT_COLORS.contains(&name.as_str()) {
                    assert!(color(value.as_str().unwrap()).is_some(), "{mode}.{name}");
                }
            }
        }
    }

    #[test]
    fn accepted_values_replace_the_built_in_ones() {
        let base = base();
        let unit = base["layout"]["unit"].as_f64().unwrap();
        let theme = json!({
            "lineHeight": 1.5,
            "layout": { "unit": unit * 1.5 },
            "fonts": { "sans": ["Inter", "Segoe UI"] },
            "light": { "accent": "#0b6e4f" },
            "dark": { "accent": "rgb(120 220 180)" },
        });
        let applied = apply(&base, &theme);
        assert!(applied.problems.is_empty(), "{:?}", applied.problems);
        assert_eq!(applied.value["lineHeight"], 1.5);
        assert_eq!(applied.value["layout"]["unit"], unit * 1.5);
        assert_eq!(applied.value["fonts"]["sans"][0], "Inter");
        assert_eq!(applied.value["light"]["accent"], "#0b6e4f");
        assert_eq!(applied.value["dark"]["accent"], "rgb(120 220 180)");
        // Untouched values stay.
        assert_eq!(applied.value["light"]["ink"], base["light"]["ink"]);
        assert_eq!(applied.value["heat"], base["heat"]);
    }

    #[test]
    fn invalid_unknown_and_protected_values_are_skipped_and_reported() {
        let base = base();
        let unit = base["layout"]["unit"].as_f64().unwrap();
        let theme = json!({
            "fontSize": 40,
            "lineHeight": "tall",
            "layout": { "unit": unit * 10.0, "nonsense": 4 },
            "fonts": { "sans": ["C:\\fonts\\evil.ttf"], "emoji": ["Segoe UI Emoji"] },
            "light": { "accent": "url(https://example.com)", "t-med": "1ms", "glow": "#ffffff" },
            "dark": "black",
            "heat": { "opacity": 1 },
            "script": "alert(1)",
        });
        let applied = apply(&base, &theme);
        assert_eq!(applied.value, base, "nothing invalid was applied");
        let has = |p: Problem| applied.problems.contains(&p);
        for key in [
            "lineHeight",
            "layout.unit",
            "fonts.sans",
            "light.accent",
            "dark",
        ] {
            assert!(
                has(Problem::Invalid(key.into())),
                "{key}: {:?}",
                applied.problems
            );
        }
        for key in ["layout.nonsense", "fonts.emoji", "light.glow", "script"] {
            assert!(has(Problem::Unknown(key.into())), "{key}");
        }
        // The base font size is the user's (Settings → Appearance).
        for key in ["fontSize", "light.t-med", "heat"] {
            assert!(has(Problem::NotThemeable(key.into())), "{key}");
        }
    }

    #[test]
    fn unreadable_text_restores_the_modes_built_in_colours() {
        let base = base();
        let theme = json!({
            "light": { "ink": "#f0f0f0", "accent": "#0b6e4f" },
            "dark": { "accent": "rgb(120 220 180)" },
        });
        let applied = apply(&base, &theme);
        assert_eq!(
            applied.value["light"], base["light"],
            "light falls back whole"
        );
        assert_eq!(applied.value["dark"]["accent"], "rgb(120 220 180)");
        assert!(matches!(
            applied.problems.as_slice(),
            [Problem::Contrast { mode: "light", ratio }] if *ratio < MIN_CONTRAST
        ));
    }

    #[test]
    fn colours_follow_the_interfaces_parser() {
        assert_eq!(color("#ff0000"), Some([1.0, 0.0, 0.0, 1.0]));
        assert_eq!(color("rgb(0 0 255 / 0.5)"), Some([0.0, 0.0, 1.0, 0.5]));
        for bad in [
            "#fff",
            "#ff00000",
            "#gg0000",
            "rgb(0 0)",
            "rgb(0 0 300)",
            "rgb(0 0 0 / 2)",
            "red",
            "rgba(0,0,0,1)",
            "",
        ] {
            assert_eq!(color(bad), None, "{bad}");
        }
        assert!((contrast([0.0; 3], [1.0; 3]) - 21.0).abs() < 0.01);
    }

    #[test]
    fn theme_files_are_listed_by_name_and_read_safely() {
        let dir = std::env::temp_dir().join(format!("argus-themes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("ocean.json"),
            r##"{ "name": "Ocean", "light": { "accent": "#00668a" } }"##,
        )
        .unwrap();
        std::fs::write(
            dir.join("autumn.json"),
            r##"{ "light": { "accent": "#a0522d" } }"##,
        )
        .unwrap();
        std::fs::write(dir.join("broken.json"), "{ not json").unwrap();
        std::fs::write(dir.join("notes.txt"), "not a theme").unwrap();
        std::fs::write(dir.join(".hidden.json"), "{}").unwrap();
        std::fs::write(dir.join("huge.json"), vec![b' '; MAX_BYTES as usize + 1]).unwrap();
        let names: Vec<_> = list(&dir).into_iter().map(|e| (e.id, e.name)).collect();
        assert_eq!(
            names,
            [
                ("autumn", "autumn"),
                ("broken", "broken"),
                ("huge", "huge"),
                ("ocean", "Ocean")
            ]
            .map(|(id, name)| (id.to_owned(), name.to_owned()))
        );
        let base = base();
        assert_eq!(
            load(&base, &dir, "ocean").value["light"]["accent"],
            "#00668a"
        );
        assert_eq!(load(&base, &dir, "broken").problems, [Problem::Unreadable]);
        assert_eq!(load(&base, &dir, "huge").problems, [Problem::TooLarge]);
        assert_eq!(load(&base, &dir, "missing").problems, [Problem::Unreadable]);
        for id in ["../ocean", "a/b", "a\\b", "..", ".hidden", ""] {
            assert!(path(&dir, id).is_none(), "{id}");
            assert_eq!(load(&base, &dir, id).value, base);
        }
        assert!(list(&dir.join("missing")).is_empty());
        let before = stamp(&dir.join("ocean.json")).unwrap();
        std::fs::write(dir.join("ocean.json"), r#"{ "name": "Ocean 2" }"#).unwrap();
        assert_ne!(stamp(&dir.join("ocean.json")), Some(before));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
