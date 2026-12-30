//! Localhost page: the local web stack `haskone-dev` runs (its servers, sites and
//! problems), with buttons to start and stop it and to apply the fixes its
//! diagnosis offers. The host reads the stack's folder and runs the command
//! line for anything that changes it (`commands::dev_stack`).

use super::desk::DeskTab;
use super::section_rail::{RailEntry, RailSection, SectionCard};
use super::*;
use crate::app_command::{AppCommand, RequestMeta};
use crate::commands::{DevAction, DevFinding, DevSite, DevStackTarget, DevStackView};
use crate::frontend::logos;
use crate::frontend::widgets::{ButtonExt, Tone};

impl Desktop {
    /// The page asks for the stack's state on each poll, and for a diagnosis
    /// on arrival and whenever a start or stop has just settled: diagnosis
    /// probes ports and files, so it is not repeated every second.
    pub(in crate::frontend) fn poll_stack(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.poll_logs(window, cx);
        let epoch = self.nav.page_epoch;
        let busy = self
            .held
            .dev_stack
            .get()
            .is_some_and(|view| view.starting || view.stopping);
        let settled = self.nav.stack_busy && !busy;
        self.nav.stack_busy = busy;
        if self.nav.stack_epoch != Some(epoch) || settled {
            self.nav.stack_epoch = Some(epoch);
            self.stack_diagnose(window, cx);
            return;
        }
        self.request(
            AppCommand::DevStack { diagnose: false },
            Some(Answer::DevStack),
            RequestMeta::default(),
            window,
            cx,
        );
    }

    /// Asks for the stack's state with a fresh diagnosis; the problems card
    /// says it is checking until the answer comes.
    pub(in crate::frontend) fn stack_diagnose(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.held.forget(&Answer::DevStackFindings);
        self.request(
            AppCommand::DevStack { diagnose: true },
            Some(Answer::DevStackFindings),
            RequestMeta::default(),
            window,
            cx,
        );
    }

    pub(in crate::frontend) fn stack_open(
        &mut self,
        target: DevStackTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.request(
            AppCommand::DevStackOpen { target },
            None,
            RequestMeta::default(),
            window,
            cx,
        );
    }

    /// The page in the frame it shares with Intelligence (`desk`): Overview
    /// is the server's state, its figures and a table of the servers, or
    /// before the first setup the card that offers it; Projects is a table
    /// (both `stack_table`); Issues, Software and Config are cards.
    pub(in crate::frontend) fn stack_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let view = self.held.dev_stack.get().cloned();
        let findings = self.held.dev_findings.get().cloned();
        let tab = |key, name: &str, icon, dot| DeskTab {
            key,
            name: label(name),
            icon,
            dot,
        };
        let found = findings.as_ref().is_some_and(|f| !f.is_empty());
        let mut tabs = vec![
            tab("overview", "stack.overview", "ServerIcon", false),
            tab("projects", "stack.sites", "CodeIcon", false),
            tab("problems", "stack.problems", "DiagnoseIcon", found),
        ];
        // Before the first setup there is no folder to list or add to.
        if !view.as_ref().is_some_and(|v| v.set_up) {
            tabs.remove(1);
        }
        if view.as_ref().is_some_and(|v| !v.services.is_empty()) {
            tabs.push(tab(
                "versions",
                "stack.versions.title",
                "DownloadIcon",
                false,
            ));
        }
        tabs.push(tab(
            "settings",
            "stack.settings.title",
            "SettingsIcon",
            false,
        ));
        // A tab that went (the server's folder was changed) leaves the first.
        if !tabs.iter().any(|tab| tab.key == self.desk("stack").tab) {
            self.desk_open("stack", "overview", cx);
        }
        let current = self.desk("stack").tab;
        let Some(view) = view else {
            // The first answer has not come yet: say so instead of a blank page.
            let text = label("stack.checking");
            let waiting = self.setting(
                "stack-waiting",
                self.glyph("ServerIcon"),
                text.clone(),
                None,
                None,
                Vec::new(),
            );
            let body = self.stack_cards(current, vec![(waiting, vec![text])], window, cx);
            return self.desk_frame("stack", tabs, Vec::new(), body, cx);
        };
        let body = match current {
            "problems" => {
                let cards = self.stack_problems(&view, findings.as_deref(), cx);
                let cards = self.stack_cards(current, cards, window, cx);
                if self.logs_shown() {
                    let issues = findings.as_ref().map_or(0, |f| f.len());
                    let panel = self.stack_log_panel(&view, cx);
                    Self::logs_under_issues(cards, issues, panel)
                } else {
                    cards
                }
            }
            "versions" => {
                let cards = self.stack_versions(&view, cx);
                self.stack_cards(current, cards, window, cx)
            }
            "settings" => {
                let mut cards = self.stack_settings(&view, window, cx);
                if let Some(on) = view.test_names {
                    let settings = view.settings.as_ref();
                    let card = super::stack_domain::LocalDomain {
                        on,
                        domain: settings
                            .map_or(haskone_core::sites::DEFAULT_DOMAIN, |s| s.domain.as_str()),
                        https: settings.is_some_and(|s| s.https_port.is_some()),
                        trusted: view.https_trusted,
                    };
                    cards.insert(0, self.stack_local_domain(card, window, cx));
                }
                self.stack_cards(current, cards, window, cx)
            }
            "projects" => self.stack_projects(&view, window, cx),
            _ if view.set_up => self.stack_overview(&view, window, cx),
            _ => {
                let card = self.stack_setup_card(&view, cx);
                let terms = vec![label("stack.server"), label("stack.desc")];
                self.stack_cards(current, vec![(card, terms)], window, cx)
            }
        };
        let mut actions = if view.set_up {
            self.stack_actions(&view, cx)
        } else {
            Vec::new()
        };
        if current == "projects" && !actions.is_empty() {
            // The server's folder and logs wait on the other tabs.
            let power = actions.swap_remove(0);
            actions = self.stack_project_actions(power, &view, window, cx);
        }
        self.desk_frame("stack", tabs, actions, body, cx)
    }

    /// A tab of cards, each with the words the search finds it by.
    fn stack_cards(
        &mut self,
        key: &'static str,
        cards: Vec<(AnyElement, Vec<String>)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let section = RailSection {
            entry: RailEntry {
                key,
                name: String::new(),
                icon: "ServerIcon",
                dot: None,
            },
            cards: cards
                .into_iter()
                .map(|(element, terms)| SectionCard::new(element, terms))
                .collect(),
            overlays: Vec::new(),
        };
        self.section_page(
            "stack",
            |this| &mut this.nav.stack_rail,
            vec![section],
            window,
            cx,
        )
    }

    /// What the server can do now, at the end of the strip.
    fn stack_actions(&self, view: &DevStackView, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let can_start = view.cli_found && !view.running && !view.starting;
        let can_stop = (view.running || view.starting) && !view.stopping;
        // Colour only where the button can act, so a dimmed colour never
        // reads as ready: Start in the accent while stopped; while running,
        // Open in browser in the accent and Stop in the danger colour.
        let start_tone = if can_start { Tone::Accent } else { Tone::Plain };
        let stop_tone = if can_stop { Tone::Danger } else { Tone::Plain };
        let open_tone = if view.running {
            Tone::Accent
        } else {
            Tone::Plain
        };
        let mut actions = vec![
            self.btn(
                "stack-start",
                tr!("stack.startNamed", name = label("shell.page.stack")),
                Some("PlayIcon"),
                start_tone,
            )
            .inert_dimmed(!can_start)
            .on_click(cx.listener(|this, _, window, cx| {
                this.nav.stack_busy = true;
                this.request(
                    AppCommand::DevStackStart,
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                )
            }))
            .into_any_element(),
            self.btn(
                "stack-stop",
                tr!("stack.stopNamed", name = label("shell.page.stack")),
                Some("StopIcon"),
                stop_tone,
            )
            .inert_dimmed(!can_stop)
            .on_click(cx.listener(|this, _, window, cx| {
                this.nav.stack_busy = true;
                this.request(
                    AppCommand::DevStackStop,
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                )
            }))
            .into_any_element(),
            // http://localhost: the landing page that lists every site.
            self.btn(
                "stack-open",
                label("stack.openLocalhost"),
                Some("GlobeIcon"),
                open_tone,
            )
            .inert_dimmed(!view.running)
            .on_click({
                let http = view.settings.as_ref().map_or(80, |s| s.http_port);
                cx.listener(move |this, _, window, cx| {
                    let address = haskone_core::sites::address("http", "localhost", http);
                    this.stack_open(DevStackTarget::Address(address), window, cx)
                })
            })
            .into_any_element(),
            // The server's own folder (binaries, data, logs); the projects
            // folder has its button over the projects.
            self.btn(
                "stack-folder",
                label("stack.serverFolder"),
                Some("FolderOpenIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.stack_open(DevStackTarget::Folder(None), window, cx)
            }))
            .into_any_element(),
            self.btn(
                "stack-logs",
                label("stack.logs"),
                Some("NotesIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(|this, _, window, cx| this.logs_open(window, cx)))
            .into_any_element(),
        ];
        // Start or Stop, whichever the server's state calls for.
        let up = view.running || view.starting;
        actions.remove(usize::from(!up));
        actions
    }

    /// Before the first setup: what the server is, where it goes, and the
    /// buttons that set it up.
    fn stack_setup_card(&self, view: &DevStackView, cx: &mut Context<Self>) -> AnyElement {
        let error = if !view.cli_found {
            Some(label("stack.noCli"))
        } else {
            view.problem.clone()
        };
        self.feature(
            "stack",
            "ServerIcon",
            // "Server": the tab already says Localhost; the tray and the
            // window's menu, with no tab around them, say "Local server".
            label("stack.server"),
            label("stack.desc"),
            label("stack.state.stopped"),
            "off",
            self.stack_setup_note(view),
            error.map(|e| e.into_any_element()),
            self.stack_setup_controls(view, cx),
            None,
        )
        .element
    }

    /// What diagnosis found, a card each with its evidence and the fixes it
    /// offers; while checking, or with nothing found, one card that says so.
    /// Each with the words the section search finds it by.
    fn stack_problems(
        &self,
        view: &DevStackView,
        findings: Option<&[DevFinding]>,
        cx: &mut Context<Self>,
    ) -> Vec<(AnyElement, Vec<String>)> {
        let p = self.nav.palette;
        // The host diagnoses only with the command line and a set-up stack;
        // without them no findings come, so say why instead of "Checking…".
        let cannot = if !view.cli_found {
            Some("stack.cantCheck")
        } else if !view.set_up {
            Some("stack.nothingToCheck")
        } else {
            None
        };
        let mut check = Some(
            self.btn(
                "stack-check",
                label("stack.checkAgain"),
                Some("RefreshIcon"),
                Tone::Plain,
            )
            .inert_dimmed(findings.is_none() || cannot.is_some())
            .on_click(cx.listener(|this, _, window, cx| this.stack_diagnose(window, cx)))
            .into_any_element(),
        );
        let Some(findings) = findings.filter(|f| !f.is_empty() && cannot.is_none()) else {
            let title = if let Some(key) = cannot {
                label(key)
            } else if findings.is_none() {
                label("stack.checking")
            } else {
                label("stack.noProblems")
            };
            let card = self.setting(
                "stack-problems",
                self.glyph("DiagnoseIcon"),
                title.clone(),
                None,
                None,
                check.into_iter().collect(),
            );
            return vec![(card, vec![title])];
        };
        let mut cards = Vec::new();
        for (index, finding) in findings.iter().enumerate() {
            let desc = (!finding.details.is_empty()).then(|| {
                div()
                    .flex()
                    .flex_col()
                    .children(finding.details.iter().map(|d| div().child(d.clone())))
                    .into_any_element()
            });
            let body = (!finding.actions.is_empty()).then(|| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .children(
                        finding
                            .actions
                            .iter()
                            .map(|action| self.stack_action(index, action, view, cx)),
                    )
                    .into_any_element()
            });
            let mut terms = vec![finding.summary.clone()];
            terms.extend(finding.details.iter().cloned());
            terms.extend(finding.actions.iter().map(|a| a.text.clone()));
            cards.push((
                self.setting_card(
                    &format!("stack-problem-{index}"),
                    icon("DiagnoseIcon", p.danger)
                        .size(px(20.))
                        .into_any_element(),
                    finding.summary.clone(),
                    desc,
                    None,
                    // Check again sits on the first card only.
                    check.take().into_iter().collect(),
                    body,
                ),
                terms,
            ));
        }
        cards
    }

    /// One fix: its number and what it does, with a button when the app can
    /// carry it out (after asking).
    fn stack_action(
        &self,
        index: usize,
        action: &DevAction,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if action.kind == "install" {
            return self.stack_install_action(index, action, view, cx);
        }
        // The command line's own text stays what the confirmation sends
        // back (`--expect`); the row says it in the user's language.
        let shown = match action.kind.as_str() {
            "trust" => label("stack.trust"),
            _ => action.text.clone(),
        };
        let mut row = div().flex().items_center().gap(px(8.)).child(
            div()
                .flex_1()
                .min_w_0()
                .child(format!("{}. {shown}", action.number)),
        );
        if action.runs {
            let (number, text) = (action.number, action.text.clone());
            let asked = shown.clone();
            let danger = action.kind == "endProcess";
            row = row.child(
                self.btn_small(
                    SharedString::from(format!("stack-fix-{index}-{number}")),
                    label("stack.fix"),
                    Some(if danger { "EndIcon" } else { "CheckIcon" }),
                    if danger { Tone::Danger } else { Tone::Plain },
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    let text = text.clone();
                    this.ask(
                        label("stack.fixTitle"),
                        asked.clone(),
                        label("stack.fix"),
                        danger,
                        move |this, window, cx| {
                            this.request(
                                AppCommand::DevStackFix {
                                    number,
                                    text: text.clone(),
                                },
                                None,
                                RequestMeta::default(),
                                window,
                                cx,
                            )
                        },
                        window,
                        cx,
                    )
                })),
            );
        }
        row.into_any_element()
    }

    /// The app's own mark, for what is its own.
    pub(super) fn brand_mark(&self) -> AnyElement {
        img("argus/logo.svg").size(px(20.)).into_any_element()
    }

    /// A card's icon: the logo named, or the interface icon `fallback` for
    /// none (or one without a logo).
    pub(super) fn stack_logo(&self, logo: Option<&str>, fallback: &str) -> AnyElement {
        match logo.and_then(|name| logos::logo(name, &self.nav.palette)) {
            Some(logo) => logo.into_any_element(),
            None => self.glyph(fallback),
        }
    }

    /// A Node app's switch: run it with the server, or serve the folder.
    pub(super) fn stack_site_app(
        &self,
        index: usize,
        site: &DevSite,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let on = site.app_port == 0;
        let key = if on {
            "stack.app.run"
        } else {
            "stack.app.stop"
        };
        let name = site.name.clone();
        self.btn(
            SharedString::from(format!("stack-site-app-{index}")),
            label(key),
            Some(if on { "PlayIcon" } else { "StopIcon" }),
            Tone::Plain,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.request(
                AppCommand::DevSiteApp {
                    site: name.clone(),
                    on,
                },
                None,
                RequestMeta::default(),
                window,
                cx,
            )
        }))
        .into_any_element()
    }
}
