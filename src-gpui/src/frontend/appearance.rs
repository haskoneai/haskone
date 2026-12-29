//! Interface scale, base font size and font families.
//!
//! Scaling grows the window's scale factor and shrinks its content viewport.
//! Layout, painting, pointer coordinates and caption hit testing stay aligned.
//! Font size scales text from a 13 px baseline; spacing and controls keep their pixels.
//! The families the user chose take the place of the theme's (`theme::choose_font`).
//! A user theme from the `themes` folder may replace the built-in one (`themeFile`).
use super::{prefs::Prefs, theme};
use argus_view_logic::fonts::{self, FontRole};
use argus_view_logic::themes;
use gpui_kit::{App, Window};
use serde_json::Value;
use std::ops::RangeInclusive;

/// `fontFamily`: the interface's family, absent or null for the theme's.
pub const FONT_FAMILY: &str = FontRole::Interface.key();
/// `monoFontFamily`: the family of paths, commands and addresses.
pub const MONO_FAMILY: &str = FontRole::Mono.key();

/// `uiScale`: percent of the display scale.
pub static SCALE: Setting = Setting {
    key: "uiScale",
    range: 80..=150,
    default: 100,
};
/// `fontSize`: the base font size in pixels.
pub static FONT_SIZE: Setting = Setting {
    key: "fontSize",
    range: 11..=20,
    default: 13,
};

pub struct Setting {
    pub key: &'static str,
    pub range: RangeInclusive<u32>,
    pub default: u32,
}

impl Setting {
    /// The stored value when it is an integer in range, else the default.
    pub fn load(&self, prefs: &Prefs) -> u32 {
        self.valid(&prefs.get(self.key, Value::Null))
            .unwrap_or(self.default)
    }

    fn valid(&self, value: &Value) -> Option<u32> {
        let value = value.as_f64()?;
        (value.fract() == 0.
            && value >= f64::from(*self.range.start())
            && value <= f64::from(*self.range.end()))
        .then_some(value as u32)
    }

    /// What typed text commits as: a number is rounded into the range,
    /// anything else gives the default (the interface's `onChange`).
    pub fn parse(&self, text: &str) -> u32 {
        match crate::regional::parse_decimal(text) {
            Some(value) => value
                .clamp(f64::from(*self.range.start()), f64::from(*self.range.end()))
                .round() as u32,
            _ => self.default,
        }
    }

    /// One step of the box's text up or down, as Chromium steps a number
    /// input (`step="1"`) from its spin button or arrow keys: text that is not
    /// a number starts at the minimum, a value past the end it moves away
    /// from comes back to that end, a fraction goes to the next whole number
    /// that way, and a value at (or past) the end it moves toward stays
    /// (`None`).
    pub fn spin(&self, text: &str, up: bool) -> Option<u32> {
        let (min, max) = (*self.range.start(), *self.range.end());
        let Some(value) = crate::regional::parse_decimal(text) else {
            return Some(min);
        };
        let (low, high) = (f64::from(min), f64::from(max));
        let next = if up {
            if value < low {
                return Some(min);
            }
            if value >= high {
                return None;
            }
            if value.fract() == 0. {
                value + 1.
            } else {
                value.ceil()
            }
        } else {
            if value > high {
                return Some(max);
            }
            if value <= low {
                return None;
            }
            if value.fract() == 0. {
                value - 1.
            } else {
                value.floor()
            }
        };
        Some(next.clamp(low, high) as u32)
    }
}

/// Zooms the window's content to `scale` percent of the display scale.
pub fn apply_scale(scale: u32, window: &mut Window, cx: &mut App) {
    window.set_content_zoom(scale as f32 / 100., cx);
}

/// Sets the base font size text sizes follow. The caller applies the theme
/// again and redraws the window.
pub fn apply_font_size(size: u32) {
    theme::set_font_size(size as f32);
}

/// The family saved for `role`; a value that names no family (written by
/// hand or by another version) is the theme's.
pub fn saved_family(prefs: &Prefs, role: FontRole) -> Option<String> {
    fonts::saved(&prefs.get(role.key(), Value::Null))
}

/// Takes up the saved families. The caller applies the theme, which finds
/// them, or falls back to the theme's where one is missing.
pub fn apply_font_families(prefs: &Prefs) {
    for role in FontRole::ALL {
        theme::choose_font(role, saved_family(prefs, role));
    }
}

/// `themeFile`: the user theme in use, by file name without `.json`; absent
/// for the built-in theme (`argus_view_logic::themes`).
pub const THEME_FILE: &str = themes::PREFERENCE;

/// The user theme in effect and what it could not apply, kept for the
/// settings page and for reloading the file when it changes.
#[derive(Clone, Default)]
pub struct ThemeFile {
    pub id: Option<String>,
    pub problems: Vec<themes::Problem>,
    stamp: Option<(std::time::SystemTime, u64)>,
}

thread_local! {
    static THEME: std::cell::RefCell<ThemeFile> = std::cell::RefCell::default();
}

/// The folder user themes are kept in, beside the settings.
pub fn themes_dir(config: &std::path::Path) -> std::path::PathBuf {
    config.join(themes::FOLDER)
}

/// The theme saved in the preferences; a value that names no theme file (or
/// is not a valid name) is the built-in theme.
pub fn saved_theme(prefs: &Prefs) -> Option<String> {
    prefs
        .get(THEME_FILE, Value::Null)
        .as_str()
        .filter(|id| themes::valid_id(id))
        .map(str::to_owned)
}

/// Puts theme `id` from `dir` in effect, or the built-in theme with `None`.
/// The caller applies the theme again (`Desktop::set_theme`) and redraws.
pub fn apply_theme_file(id: Option<String>, dir: &std::path::Path) {
    let file = match &id {
        None => {
            theme::set_design(None);
            ThemeFile::default()
        }
        Some(name) => {
            let applied = themes::load(theme::built_in(), dir, name);
            if !applied.problems.is_empty() {
                log::warn!(
                    "theme {name}: {} value(s) not applied",
                    applied.problems.len()
                );
            }
            theme::set_design(Some(applied.value));
            ThemeFile {
                stamp: themes::path(dir, name).and_then(|path| themes::stamp(&path)),
                problems: applied.problems,
                id,
            }
        }
    };
    THEME.with(|theme| *theme.borrow_mut() = file);
}

/// The user theme in effect and its problems.
pub fn theme_file() -> ThemeFile {
    THEME.with(|theme| theme.borrow().clone())
}

/// Whether the file of the theme in effect changed since it was read
/// (edited, replaced or removed), so it should be applied again.
pub fn theme_file_changed(dir: &std::path::Path) -> bool {
    THEME.with(|theme| {
        let theme = theme.borrow();
        theme.id.as_deref().is_some_and(|id| {
            themes::path(dir, id).and_then(|path| themes::stamp(&path)) != theme.stamp
        })
    })
}

/// The font dialog's search box (`overlay.forms`).
pub const FONT_SEARCH: &str = "fontSearch";

/// The family in use for `role` in words: the theme's as the default, the
/// one chosen, or why the one chosen is not in use.
pub fn described_family(role: FontRole) -> String {
    use argus_core::tr;
    match theme::chosen_font(role) {
        theme::Chosen::Default => {
            tr!(
                "settings.appearance.fontDefault",
                name = theme::theme_font(role)
            )
        }
        theme::Chosen::Applied(name) => name.to_string(),
        theme::Chosen::Missing(name) => tr!("settings.appearance.fontMissing", name = name),
        theme::Chosen::Unsuitable(name) => {
            tr!("settings.appearance.fontUnsuitable", name = name)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn stored_values_are_integers_in_range() {
        assert_eq!(SCALE.valid(&json!(125)), Some(125));
        assert_eq!(SCALE.valid(&json!(125.0)), Some(125));
        assert_eq!(SCALE.valid(&json!(125.5)), None);
        assert_eq!(SCALE.valid(&json!(999)), None);
        assert_eq!(SCALE.valid(&json!("125")), None);
        assert_eq!(FONT_SIZE.valid(&json!(11)), Some(11));
        assert_eq!(FONT_SIZE.valid(&json!(21)), None);
    }

    #[test]
    fn typed_values_round_into_range() {
        assert_eq!(SCALE.parse("125"), 125);
        assert_eq!(SCALE.parse(" 124.6 "), 125);
        assert_eq!(SCALE.parse("10"), 80);
        assert_eq!(SCALE.parse("1e3"), 150);
        assert_eq!(SCALE.parse(""), 100);
        assert_eq!(SCALE.parse("abc"), 100);
        assert_eq!(FONT_SIZE.parse("19.5"), 20);
        assert_eq!(FONT_SIZE.parse("-4"), 11);
    }

    /// The cases measured on the interface's font size box (11–20).
    #[test]
    fn spinning_steps_text_like_chromium() {
        let spin = |text, up| FONT_SIZE.spin(text, up);
        assert_eq!(spin("15", true), Some(16));
        assert_eq!(spin("15", false), Some(14));
        assert_eq!(spin("20", true), None);
        assert_eq!(spin("11", false), None);
        assert_eq!(spin("", true), Some(11));
        assert_eq!(spin("", false), Some(11));
        assert_eq!(spin("25", false), Some(20));
        assert_eq!(spin("25", true), None);
        assert_eq!(spin("5", true), Some(11));
        assert_eq!(spin("5", false), None);
        assert_eq!(spin("-3", true), Some(11));
        assert_eq!(spin("1e1", true), Some(11));
        assert_eq!(spin("12.5", true), Some(13));
        assert_eq!(spin("12.2", true), Some(13));
        assert_eq!(spin("12.5", false), Some(12));
        assert_eq!(spin("12.2", false), Some(12));
        assert_eq!(SCALE.spin("150", true), None);
        assert_eq!(SCALE.spin("abc", false), Some(80));
    }
}
