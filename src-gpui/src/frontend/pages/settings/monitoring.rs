//! System monitor: one switch over the pages that watch the PC, and one for
//! each of them (`argus_view_logic::page_tabs`). They show and hide tabs;
//! recording, rules and alerts have settings of their own and go on. Labs,
//! last, shows the features still in progress: the Devices page and the AI
//! router's own tabs on Intelligence.
use super::super::section_rail::SectionCard;
use super::*;

impl Desktop {
    /// The pages the navigation shows, without one a link opened.
    pub(in crate::frontend) fn shown_pages(&self) -> ShownPages {
        shown_pages(&self.prefs, self.options.test)
    }

    pub(in crate::frontend) fn monitoring_on(&self) -> bool {
        self.prefs.get(page_tabs::MONITORING, true)
    }

    /// Whether features still in progress show (`page_tabs::LABS`).
    pub(in crate::frontend) fn labs_on(&self) -> bool {
        page_tabs::labs_on(
            |key| self.prefs.values().get(key).and_then(Value::as_bool),
            self.options.test,
        )
    }

    /// The Labs switch.
    pub(in crate::frontend) fn show_labs(
        &mut self,
        on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prefs.set(page_tabs::LABS, on);
        self.leave_hidden_page(window, cx);
        cx.notify();
    }

    fn monitoring_page_on(&self, page: Page) -> bool {
        page_tabs::chosen(
            page,
            |key| self.prefs.values().get(key).and_then(Value::as_bool),
            self.options.test,
        )
    }

    /// The switch over every monitoring page.
    pub(in crate::frontend) fn show_monitoring(
        &mut self,
        on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prefs.set(page_tabs::MONITORING, on);
        if on {
            let keys = page_tabs::turned_on_with_all(
                |key| self.prefs.values().get(key).and_then(Value::as_bool),
                self.options.test,
            )
            .collect::<Vec<_>>();
            for key in keys {
                self.prefs.set(key, true);
            }
        }
        self.leave_hidden_page(window, cx);
        cx.notify();
    }

    /// The switch of one monitoring page, by the preference that saves it.
    pub(in crate::frontend) fn show_monitoring_page(
        &mut self,
        key: &str,
        on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prefs.set(key, on);
        self.leave_hidden_page(window, cx);
        cx.notify();
    }

    /// Hiding the page that is open leaves it.
    fn leave_hidden_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.shown_pages();
        if !shown.has(self.nav.page) {
            let page = shown.at_start(self.prefs.get("startPage", Value::Null).as_str());
            self.act(FrontendAction::Page(page), window, cx);
        }
    }

    pub(super) fn monitoring_cards(
        &mut self,
        cards: &mut Vec<SectionCard>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let on = self.monitoring_on();
        let switch = self.toggle(
            page_tabs::MONITORING,
            label("settings.monitoring.title"),
            on,
            false,
            |this, on, window, cx| this.show_monitoring(on, window, cx),
            window,
            cx,
        );
        cards.push(self.setting_text(
            page_tabs::MONITORING,
            "GaugeIcon",
            "settings.monitoring.title",
            "settings.monitoring.desc",
            vec![switch],
        ));
        for (page, key) in page_tabs::MONITORING_PAGES {
            let title = format!("shell.page.{page}");
            let switch = self.toggle(
                key,
                label(&title),
                self.monitoring_page_on(page),
                false,
                move |this, on, window, cx| this.show_monitoring_page(key, on, window, cx),
                window,
                cx,
            );
            cards.push(
                self.setting_text(
                    key,
                    PAGES[page.index()].1,
                    &title,
                    &format!("settings.monitoring.{page}"),
                    vec![switch],
                )
                .folded("monitoringPages", on),
            );
        }
        let labs = self.toggle(
            page_tabs::LABS,
            label("settings.labs.title"),
            self.labs_on(),
            false,
            |this, on, window, cx| this.show_labs(on, window, cx),
            window,
            cx,
        );
        cards.push(self.setting_text(
            page_tabs::LABS,
            "SparkleIcon",
            "settings.labs.title",
            "settings.labs.desc",
            vec![labs],
        ));
    }
}
