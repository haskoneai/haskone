//! The theme file card in Language and appearance: the built-in theme or a
//! user theme from the `themes` folder, the folder itself, and what the
//! theme in use could not apply (`argus_view_logic::themes`).
use super::*;
use argus_view_logic::themes::{self, Problem};

/// At most this many problems are listed; a longer list ends in an ellipsis.
const SHOWN_PROBLEMS: usize = 5;

thread_local! {
    /// The folder's themes, read again when the folder changes (a theme
    /// added, removed or renamed), not on every frame.
    static LISTED: std::cell::RefCell<Option<(Option<std::time::SystemTime>, Vec<themes::Entry>)>> =
        const { std::cell::RefCell::new(None) };
}

/// The themes in `dir`, by name.
fn listed(dir: &std::path::Path) -> Vec<themes::Entry> {
    let modified = std::fs::metadata(dir).and_then(|meta| meta.modified()).ok();
    LISTED.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((stamp, entries)) = cache.as_ref()
            && *stamp == modified
            && modified.is_some()
        {
            return entries.clone();
        }
        let entries = themes::list(dir);
        *cache = Some((modified, entries.clone()));
        entries
    })
}

/// One problem of the theme in use, in words.
fn described(problem: &Problem) -> String {
    match problem {
        Problem::Unreadable => label("settings.appearance.themeProblem.unreadable"),
        Problem::TooLarge => label("settings.appearance.themeProblem.tooLarge"),
        Problem::NotObject => label("settings.appearance.themeProblem.notObject"),
        Problem::Unknown(key) => tr!("settings.appearance.themeProblem.unknown", key = key),
        Problem::NotThemeable(key) => {
            tr!("settings.appearance.themeProblem.notThemeable", key = key)
        }
        Problem::Invalid(key) => tr!("settings.appearance.themeProblem.invalid", key = key),
        Problem::Contrast { mode, ratio } => {
            let ratio = crate::regional::numeric(format!("{ratio:.1}"));
            if *mode == "dark" {
                tr!(
                    "settings.appearance.themeProblem.contrastDark",
                    ratio = ratio
                )
            } else {
                tr!(
                    "settings.appearance.themeProblem.contrastLight",
                    ratio = ratio
                )
            }
        }
    }
}

impl Desktop {
    pub(super) fn theme_file_setting(
        &self,
        cx: &mut Context<Self>,
    ) -> super::super::section_rail::SectionCard {
        let entries = self
            .host
            .path()
            .app_config_dir()
            .map(|config| listed(&appearance::themes_dir(&config)))
            .unwrap_or_default();
        let current = appearance::theme_file();
        let mut options = vec![label("settings.appearance.themeBuiltIn")];
        options.extend(entries.iter().map(|entry| entry.name.clone()));
        // A theme saved but no longer in the folder shows nothing picked.
        let selected = match &current.id {
            None => Some(0),
            Some(id) => entries
                .iter()
                .position(|entry| &entry.id == id)
                .map(|index| index + 1),
        };
        let ids: Vec<Option<String>> = std::iter::once(None)
            .chain(entries.iter().map(|entry| Some(entry.id.clone())))
            .collect();
        let title = label("settings.appearance.themeTitle");
        let pick = self.select(
            "setting-themeFile",
            title.clone(),
            options,
            selected,
            false,
            move |this, index, window, cx| {
                let id = ids.get(index).cloned().flatten();
                this.preference(appearance::THEME_FILE, json!(id), window, cx);
            },
            cx,
        );
        let open = self
            .btn(
                "setting-themeFile-open",
                label("settings.appearance.themeOpen"),
                None,
                Tone::Plain,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.request(
                    crate::app_command::AppCommand::OpenThemesDir,
                    None,
                    crate::app_command::RequestMeta::default(),
                    window,
                    cx,
                );
            }))
            .into_any_element();
        let error = (!current.problems.is_empty()).then(|| {
            let mut lines: Vec<String> = current
                .problems
                .iter()
                .take(SHOWN_PROBLEMS)
                .map(described)
                .collect();
            if current.problems.len() > SHOWN_PROBLEMS {
                lines.push("…".into());
            }
            div().flex().flex_col().children(lines).into_any_element()
        });
        let desc = label("settings.appearance.themeDesc");
        let element = self.setting(
            "themeFile",
            self.glyph("ThemeIcon"),
            title.clone(),
            Some(desc.clone().into_any_element()),
            error,
            vec![pick, open],
        );
        super::super::section_rail::SectionCard::new(element, vec![title, desc])
    }
}
