//! Which pages the navigation shows: the pages that watch the PC can be
//! hidden one by one, or all together with the System monitor switch.
//!
//! Hiding a page only takes its tab away. Something that leads to a hidden
//! page (a link, a notification) still opens it, and its tab stays while it
//! is open (`ShownPages::with`).
use crate::page::Page;

/// The preference of the switch over every monitoring page (on by default).
pub const MONITORING: &str = "monitoring";

/// The pages that watch the PC, in the navigation's order, each with the
/// preference that shows it.
pub const MONITORING_PAGES: [(Page, &str); 6] = [
    (Page::Processes, "tab.processes"),
    (Page::Performance, "tab.performance"),
    (Page::Services, "tab.services"),
    (Page::Startup, "tab.startup"),
    (Page::Network, "tab.network"),
    (Page::History, "tab.history"),
];

/// The preference that shows features still in progress (off by default).
pub const LABS: &str = "labs";

/// The pages shown only with `LABS` on.
pub const LABS_PAGES: [Page; 1] = [Page::Devices];

/// Whether features still in progress show. `every` shows them unless the
/// switch says otherwise, as for `chosen`.
pub fn labs_on(get: impl Fn(&str) -> Option<bool>, every: bool) -> bool {
    get(LABS).unwrap_or(every)
}

/// Whether a new profile shows the monitoring page. Profiles from before
/// the switches keep every page (`prefs::MIGRATIONS`).
pub const fn shown_by_default(page: Page) -> bool {
    matches!(page, Page::Performance | Page::History)
}

/// The monitoring page whose switch saves `key`.
pub fn page_of(key: &str) -> Option<Page> {
    MONITORING_PAGES
        .iter()
        .find(|(_, saved)| *saved == key)
        .map(|(page, _)| *page)
}

/// What each monitoring page's own switch says, whatever the switch over
/// all of them does. `every` shows a page never chosen, rather than
/// following `shown_by_default`.
pub fn chosen(page: Page, get: impl Fn(&str) -> Option<bool>, every: bool) -> bool {
    MONITORING_PAGES
        .iter()
        .find(|(own, _)| *own == page)
        .is_none_or(|(_, key)| get(key).unwrap_or(every || shown_by_default(page)))
}

/// The preferences to turn on with the switch over every monitoring page:
/// none while a page is chosen already, else those a new profile shows, so
/// that turning it on always shows something.
pub fn turned_on_with_all(
    get: impl Fn(&str) -> Option<bool>,
    every: bool,
) -> impl Iterator<Item = &'static str> {
    let none = !MONITORING_PAGES
        .iter()
        .any(|(page, _)| chosen(*page, &get, every));
    MONITORING_PAGES
        .into_iter()
        .filter(move |(page, _)| none && shown_by_default(*page))
        .map(|(_, key)| key)
}

/// The pages the navigation shows, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShownPages(u16);

impl ShownPages {
    pub const ALL: ShownPages = ShownPages((1 << Page::ALL.len()) - 1);

    /// The pages the saved switches show; `every` as for `chosen`.
    pub fn saved(get: impl Fn(&str) -> Option<bool>, every: bool) -> Self {
        let monitoring = get(MONITORING).unwrap_or(true);
        let mut shown = ShownPages::ALL;
        for (page, _) in MONITORING_PAGES {
            if !(monitoring && chosen(page, &get, every)) {
                shown.0 &= !(1 << page.index());
            }
        }
        if !labs_on(&get, every) {
            for page in LABS_PAGES {
                shown.0 &= !(1 << page.index());
            }
        }
        shown
    }

    /// These and `page`: the page that is open keeps a tab.
    pub const fn with(self, page: Page) -> Self {
        ShownPages(self.0 | (1 << page.index()))
    }

    pub const fn has(self, page: Page) -> bool {
        self.0 & (1 << page.index()) != 0
    }

    pub fn pages(self) -> impl Iterator<Item = Page> {
        Page::ALL.into_iter().filter(move |page| self.has(*page))
    }

    pub const fn count(self) -> usize {
        self.0.count_ones() as usize
    }

    /// Where the page is among these, from 0.
    pub fn position(self, page: Page) -> Option<usize> {
        self.pages().position(|shown| shown == page)
    }

    /// The page a Ctrl+digit shortcut goes to: 1 to 9 the first nine, 0 the
    /// tenth.
    pub fn by_digit(self, digit: u32) -> Option<Page> {
        let index = match digit {
            0 => 9,
            1..=9 => digit as usize - 1,
            _ => return None,
        };
        self.pages().nth(index)
    }

    /// The digit of the page's Ctrl+digit shortcut, if it has one.
    pub fn digit(self, page: Page) -> Option<u32> {
        match self.position(page)? {
            index @ 0..=8 => Some(index as u32 + 1),
            9 => Some(0),
            _ => None,
        }
    }

    /// The page after `page` (Ctrl+Tab), or before it with `back`
    /// (Ctrl+Shift+Tab), going round at either end.
    pub fn next(self, page: Page, back: bool) -> Page {
        let shown = self.with(page);
        let count = shown.count();
        let step = if back { count - 1 } else { 1 };
        shown
            .position(page)
            .and_then(|at| shown.pages().nth((at + step) % count))
            .unwrap_or(page)
    }

    /// The pages a start can open on (the `startPage` preference).
    pub fn start_pages(self) -> impl Iterator<Item = Page> {
        self.pages().filter(|page| page.opens_at_start())
    }

    /// The page a start opens on: the saved `startPage` ("Open on") when it
    /// names one of `start_pages`; otherwise Welcome, which is always shown.
    pub fn at_start(self, saved: Option<&str>) -> Page {
        saved
            .and_then(Page::named)
            .filter(|page| page.opens_at_start() && self.has(*page))
            .unwrap_or(Page::Welcome)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        LABS, LABS_PAGES, MONITORING, MONITORING_PAGES, ShownPages, chosen, page_of,
        shown_by_default, turned_on_with_all,
    };
    use crate::page::Page;

    fn saved(values: &[(&str, bool)]) -> ShownPages {
        ShownPages::saved(read(values), false)
    }

    fn read<'a>(values: &'a [(&'a str, bool)]) -> impl Fn(&str) -> Option<bool> + 'a {
        |key| values.iter().find(|(own, _)| *own == key).map(|v| v.1)
    }

    fn list(shown: ShownPages) -> Vec<Page> {
        shown.pages().collect()
    }

    #[test]
    fn a_new_profile_shows_two_monitoring_pages_and_everything_else() {
        assert_eq!(
            list(saved(&[])),
            [
                Page::Welcome,
                Page::Stack,
                Page::Ai,
                Page::Chat,
                Page::Performance,
                Page::History,
                Page::Components,
                Page::Settings,
                Page::About
            ]
        );
        assert_eq!(ShownPages::saved(|_| None, true), ShownPages::ALL);
        assert_eq!(list(ShownPages::ALL), Page::ALL);
    }

    #[test]
    fn each_switch_moves_its_own_page_and_the_main_one_hides_them_all() {
        for (page, key) in MONITORING_PAGES {
            assert_eq!(page_of(key), Some(page));
            assert!(saved(&[(key, true)]).has(page));
            assert!(!saved(&[(key, false)]).has(page));
            let hidden = saved(&[(MONITORING, false), (key, true)]);
            assert!(!hidden.has(page), "{page}");
            // What was chosen is kept for when they come back.
            assert!(chosen(page, read(&[(key, true)]), false));
        }
        assert_eq!(page_of(MONITORING), None);
        let hidden = saved(&[(MONITORING, false)]);
        assert_eq!(
            list(hidden),
            [
                Page::Welcome,
                Page::Stack,
                Page::Ai,
                Page::Chat,
                Page::Components,
                Page::Settings,
                Page::About
            ]
        );
    }

    #[test]
    fn labs_show_the_pages_still_in_progress() {
        for page in LABS_PAGES {
            assert!(!saved(&[]).has(page), "{page}");
            assert!(saved(&[(LABS, true)]).has(page), "{page}");
            assert!(!saved(&[(LABS, true), (MONITORING, false)]).has(Page::Processes));
            // A test instance shows them unless told otherwise.
            assert!(ShownPages::saved(|_| None, true).has(page));
            assert!(!ShownPages::saved(read(&[(LABS, false)]), true).has(page));
        }
    }

    #[test]
    fn turning_monitoring_on_always_shows_a_page() {
        assert_eq!(turned_on_with_all(|_| None, false).count(), 0);
        let one = [("tab.services", true)];
        assert_eq!(turned_on_with_all(read(&one), false).count(), 0);
        let on: Vec<_> = turned_on_with_all(|_| Some(false), false).collect();
        assert_eq!(on, ["tab.performance", "tab.history"]);
        for key in on {
            assert!(shown_by_default(page_of(key).unwrap()));
        }
    }

    #[test]
    fn digits_count_the_pages_shown() {
        let all = ShownPages::ALL;
        assert_eq!(all.by_digit(1), Some(Page::Welcome));
        assert_eq!(all.by_digit(4), Some(Page::Devices));
        assert_eq!(all.by_digit(5), Some(Page::Chat));
        assert_eq!(all.by_digit(0), Some(Page::Network));
        assert_eq!(all.digit(Page::History), None);
        assert_eq!(all.digit(Page::Components), None);
        assert_eq!(all.by_digit(10), None);
        assert_eq!(all.digit(Page::About), None);
        let few = saved(&[]);
        assert_eq!(few.by_digit(2), Some(Page::Stack));
        assert_eq!(few.by_digit(0), None);
        assert_eq!(few.digit(Page::Processes), None);
        for shown in [all, few] {
            for page in shown.pages() {
                if let Some(digit) = shown.digit(page) {
                    assert_eq!(shown.by_digit(digit), Some(page), "{page}");
                }
            }
        }
    }

    #[test]
    fn the_navigation_goes_round_the_pages_shown() {
        assert_eq!(
            ShownPages::ALL.next(Page::Processes, false),
            Page::Performance
        );
        assert_eq!(ShownPages::ALL.next(Page::About, false), Page::Welcome);
        let few = saved(&[]);
        assert_eq!(few.next(Page::About, false), Page::Welcome);
        assert_eq!(few.next(Page::Welcome, true), Page::About);
        assert_eq!(few.next(Page::Chat, false), Page::Performance);
        // From a hidden page that something opened, to its neighbours.
        assert_eq!(few.next(Page::Services, false), Page::History);
        assert_eq!(few.next(Page::Services, true), Page::Performance);
        for page in Page::ALL {
            let shown = few.with(page);
            assert_eq!(shown.next(shown.next(page, false), true), page);
        }
    }

    #[test]
    fn a_start_opens_on_a_saved_page_that_is_shown() {
        let all = ShownPages::ALL;
        assert_eq!(all.at_start(Some("history")), Page::History);
        assert_eq!(all.at_start(Some("ai")), Page::Ai);
        for saved in [Some("settings"), Some("components"), Some("nowhere"), None] {
            assert_eq!(all.at_start(saved), Page::Welcome);
        }
        assert_eq!(all.at_start(Some("processes")), Page::Processes);
        let few = saved(&[]);
        assert_eq!(few.at_start(None), Page::Welcome);
        assert_eq!(few.at_start(Some("processes")), Page::Welcome);
        assert_eq!(few.at_start(Some("history")), Page::History);
        assert!(few.start_pages().all(|page| few.has(page)));
        assert!(!few.start_pages().any(|page| page == Page::Settings));
    }
}
