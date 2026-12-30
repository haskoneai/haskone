//! The Localhost page's Settings section: the web server's HTTP and HTTPS
//! ports and the database's, picked from the usual choices (a port set by
//! hand in `haskone.toml` shows as one more), the sites folder, starting
//! the server when the app opens (the `stackAutostart` preference) and the
//! app's own start with Windows. Changes go through `haskone-dev set`
//! (`commands::dev_settings`); a running server takes them at its next
//! start.

use super::*;
use crate::app_command::{AppCommand, RequestMeta};
use crate::commands::DevStackView;
use crate::dev_page::DevSettings;
use crate::frontend::widgets::{ButtonExt, Tone};
use haskone_core::part::Part;

/// The preference that starts a part when the app opens.
fn autostart_key(part: Part) -> &'static str {
    match part {
        Part::Web => "stackAutostart",
        Part::Ai => "aiAutostart",
    }
}

const HTTP: &[u16] = &[80, 8080, 8000, 8888];
/// 0: HTTPS off.
const HTTPS: &[u16] = &[443, 8443, 0];
const DATABASE: &[u16] = &[3306, 3307, 3308];

/// The choices a port picker offers: the usual ones, then the current
/// port when it is none of them; and which one is current.
fn port_choices(usual: &[u16], current: u16) -> (Vec<u16>, usize) {
    let mut choices = usual.to_vec();
    let at = choices
        .iter()
        .position(|&p| p == current)
        .unwrap_or_else(|| {
            choices.push(current);
            choices.len() - 1
        });
    (choices, at)
}

/// Where starting the servers with the app stands: asked once per launch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::frontend) enum StackAutostart {
    /// Nothing asked yet.
    #[default]
    Waiting,
    /// The servers' state was asked for; the answer decides.
    Asked,
    Done,
}

/// Whether the answer `view` calls for a start of the part: set up, with
/// the command line, and neither running nor on its way.
fn wants_start(view: &DevStackView, part: Part) -> bool {
    view.cli_found
        && view.set_up
        && match part {
            Part::Web => !view.running && !view.starting && !view.stopping,
            Part::Ai => view.has_ai() && !view.ai_running && !view.ai_starting && !view.ai_stopping,
        }
}

impl Desktop {
    /// Whether the part starts when the app opens.
    fn autostarts(&self, part: Part) -> bool {
        self.prefs.get::<bool>(autostart_key(part), false)
    }

    /// With each sample, once per launch: when a preference is on, asks
    /// for the servers' state, then starts the part unless it runs.
    pub(in crate::frontend) fn stack_autostart(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.nav.stack_autostart {
            StackAutostart::Done => {}
            StackAutostart::Waiting => {
                if !Part::ALL.into_iter().any(|part| self.autostarts(part)) {
                    self.nav.stack_autostart = StackAutostart::Done;
                    return;
                }
                self.nav.stack_autostart = StackAutostart::Asked;
                self.request(
                    AppCommand::DevStack { diagnose: false },
                    Some(Answer::DevStack),
                    RequestMeta::default(),
                    window,
                    cx,
                );
            }
            StackAutostart::Asked => {
                let Some(view) = self.held.dev_stack.get() else {
                    return;
                };
                let due: Vec<Part> = Part::ALL
                    .into_iter()
                    .filter(|part| self.autostarts(*part) && wants_start(view, *part))
                    .collect();
                self.nav.stack_autostart = StackAutostart::Done;
                for part in due {
                    let command = match part {
                        Part::Web => {
                            self.nav.stack_busy = true;
                            AppCommand::DevStackStart
                        }
                        Part::Ai => AppCommand::DevAiStart,
                    };
                    self.request(command, None, RequestMeta::default(), window, cx);
                }
            }
        }
    }

    /// The Settings section's cards, each with the words search finds it by.
    pub(super) fn stack_settings(
        &self,
        view: &DevStackView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<(AnyElement, Vec<String>)> {
        let mut cards = Vec::new();
        if let Some(settings) = &view.settings {
            cards.push(self.stack_ports_card(settings, cx));
            cards.push(self.stack_database_card(settings, cx));
            cards.push(self.stack_root_card(view, cx));
            cards.push(self.stack_www_card(settings, cx));
        }
        cards.push(self.stack_autostart_card(Part::Web, !view.cli_found, window, cx));
        let windows = self.setting_toggle(
            "stack-windows",
            "settings.startup.autostart.title",
            self.held.settings.autostart,
            |enabled| AppCommand::SetAutostart { enabled },
            window,
            cx,
        );
        let title = label("settings.startup.autostart.title");
        cards.push((
            self.setting(
                "stack-windows",
                self.glyph("PowerIcon"),
                title.clone(),
                Some(label("settings.startup.autostart.desc").into_any_element()),
                None,
                vec![windows],
            ),
            vec![title],
        ));
        cards
    }

    /// Starting a part with the app; the Settings page has both.
    pub(super) fn stack_autostart_card(
        &self,
        part: Part,
        missing: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Vec<String>) {
        let (id, title, desc) = match part {
            Part::Web => (
                "stack-autostart",
                label("stack.settings.autostart.title"),
                label("stack.settings.autostart.desc"),
            ),
            Part::Ai => {
                let router = haskone_core::catalog::ai_router_name();
                (
                    "ai-autostart",
                    tr!("stack.ai.autostart.title", router = router.clone()),
                    tr!("stack.ai.autostart.desc", router = router),
                )
            }
        };
        let switch = self.toggle(
            id,
            title.clone(),
            self.autostarts(part),
            missing,
            move |this, on, _, cx| {
                this.prefs.set(autostart_key(part), on);
                cx.notify();
            },
            window,
            cx,
        );
        let card = self.setting(
            id,
            self.glyph("PlayIcon"),
            title.clone(),
            Some(desc.into_any_element()),
            None,
            vec![switch],
        );
        (card, vec![title])
    }

    /// Opens the Localhost page at its Config tab.
    pub(super) fn open_stack_config(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_section_search("stack", window, cx);
        self.desk_open("stack", "settings", cx);
        if self.nav.page != Page::Stack {
            self.act(FrontendAction::Page(Page::Stack), window, cx);
        }
        cx.notify();
    }

    /// A picker for one port, its choices led by `protocol` (HTTP, HTTPS:
    /// two pickers side by side tell themselves apart) or else "Port"; 0
    /// is HTTPS turned off.
    #[allow(clippy::too_many_arguments)]
    fn stack_port(
        &self,
        id: &'static str,
        name: String,
        setting: &'static str,
        protocol: Option<&'static str>,
        usual: &[u16],
        current: u16,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (choices, at) = port_choices(usual, current);
        let options = choices
            .iter()
            .map(|&port| match (port, protocol) {
                (0, _) => label("stack.settings.httpsOff"),
                (port, Some(protocol)) => format!("{protocol} {port}"),
                (port, None) => tr!("stack.settings.port", port = port),
            })
            .collect();
        self.select(
            SharedString::from(id),
            name,
            options,
            Some(at),
            false,
            move |this, picked, window, cx| {
                if picked == at {
                    return;
                }
                let Some(port) = choices.get(picked) else {
                    return;
                };
                this.request(
                    AppCommand::DevStackSet {
                        setting: setting.to_owned(),
                        value: port.to_string(),
                    },
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                );
            },
            cx,
        )
    }

    fn stack_ports_card(
        &self,
        settings: &DevSettings,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Vec<String>) {
        let http = self.stack_port(
            "stack-http-port",
            label("stack.settings.http"),
            "http-port",
            Some("HTTP"),
            HTTP,
            settings.http_port,
            cx,
        );
        let https = self.stack_port(
            "stack-https-port",
            label("stack.settings.https"),
            "https-port",
            Some("HTTPS"),
            HTTPS,
            settings.https_port.unwrap_or(0),
            cx,
        );
        let title = label("stack.settings.web.title");
        (
            self.setting(
                "stack-web-ports",
                self.glyph("GlobeIcon"),
                title.clone(),
                Some(label("stack.settings.web.desc").into_any_element()),
                None,
                vec![http, https],
            ),
            vec![
                title,
                label("stack.settings.http"),
                label("stack.settings.https"),
            ],
        )
    }

    fn stack_database_card(
        &self,
        settings: &DevSettings,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Vec<String>) {
        let title = label("stack.settings.database.title");
        let port = self.stack_port(
            "stack-database-port",
            title.clone(),
            "database-port",
            None,
            DATABASE,
            settings.database_port,
            cx,
        );
        (
            self.setting(
                "stack-database-port",
                self.glyph("StorageIcon"),
                title.clone(),
                Some(label("stack.settings.database.desc").into_any_element()),
                None,
                vec![port],
            ),
            vec![title],
        )
    }

    /// The stack folder, which Change… points elsewhere (not while the
    /// stack runs); the folder left behind stays as it is.
    fn stack_root_card(
        &self,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Vec<String>) {
        let busy = view.running || view.starting || view.ai_running || view.ai_starting;
        let change = self
            .btn(
                "stack-root-change",
                label("stack.settings.www.change"),
                Some("FolderOpenIcon"),
                Tone::Plain,
            )
            .inert_dimmed(busy)
            .on_click(cx.listener(|this, _, window, cx| {
                this.request(
                    AppCommand::DevStackPickRoot,
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                )
            }))
            .into_any_element();
        let title = label("stack.stackFolder");
        let desc = div()
            .flex()
            .flex_col()
            .child(view.root.clone())
            .child(label("stack.settings.root.desc"))
            .into_any_element();
        (
            self.setting(
                "stack-root",
                self.glyph("ServerIcon"),
                title.clone(),
                Some(desc),
                None,
                vec![change],
            ),
            vec![title, view.root.clone()],
        )
    }

    fn stack_www_card(
        &self,
        settings: &DevSettings,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Vec<String>) {
        let change = self
            .btn(
                "stack-www-change",
                label("stack.settings.www.change"),
                Some("FolderOpenIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.request(
                    AppCommand::DevStackPickWww,
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                )
            }))
            .into_any_element();
        let title = label("stack.settings.www.title");
        (
            self.setting(
                "stack-www",
                self.glyph("FolderIcon"),
                title.clone(),
                Some(div().child(settings.www.clone()).into_any_element()),
                None,
                vec![change],
            ),
            vec![title, settings.www.clone()],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{DATABASE, HTTPS, port_choices, wants_start};
    use crate::commands::DevStackView;
    use crate::dev_page::DevServer;
    use haskone_core::part::Part;

    #[test]
    fn a_port_set_by_hand_shows_as_one_more_choice() {
        assert_eq!(port_choices(DATABASE, 3307), (DATABASE.to_vec(), 1));
        let (choices, at) = port_choices(DATABASE, 13307);
        assert_eq!(choices.len(), DATABASE.len() + 1);
        assert_eq!(choices[at], 13307);
        assert_eq!(port_choices(HTTPS, 0).1, 2);
    }

    #[test]
    fn the_app_starts_only_a_set_up_server_at_rest() {
        let mut view = DevStackView {
            cli_found: true,
            set_up: true,
            ..DevStackView::default()
        };
        assert!(wants_start(&view, Part::Web));
        view.running = true;
        assert!(!wants_start(&view, Part::Web));
        view.running = false;
        view.set_up = false;
        assert!(!wants_start(&view, Part::Web));
    }

    #[test]
    fn the_ai_servers_start_whatever_the_web_server_does() {
        let mut view = DevStackView {
            cli_found: true,
            set_up: true,
            running: true,
            ..DevStackView::default()
        };
        assert!(!wants_start(&view, Part::Ai), "none installed");
        view.servers = vec![DevServer {
            name: "ai".into(),
            ..DevServer::default()
        }];
        assert!(wants_start(&view, Part::Ai));
        view.ai_running = true;
        assert!(!wants_start(&view, Part::Ai));
    }
}
