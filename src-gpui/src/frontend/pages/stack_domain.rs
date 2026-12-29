//! The Localhost page's Local domain card: the domain the projects get
//! besides `.localhost` (`.test` unless another is picked, or one typed
//! under Custom…), its names in the hosts file, and HTTPS for them.
//!
//! The hosts file: on when it lists every project's name, else a button
//! that adds them through `haskone-dev hosts`, which asks Windows for
//! administrator approval once. HTTPS: a button that turns it on (port 443)
//! while it is off, then one that trusts the stack's certificate authority
//! for this Windows user (`haskone-dev trust`; Windows asks to confirm),
//! then a pill, once the names work too. Each button is dimmed while its request waits on the
//! prompt, so a second press asks nothing.
//!
//! A custom domain is checked as the command line checks it
//! (`sites::valid_domain`): no real top-level domain such as `.dev`, nor
//! `.local`, so the hosts file and the certificate authority never stand in
//! for a public website.

use super::*;
use crate::app_command::{AppCommand, PendingCommand, RequestMeta};
use crate::frontend::widgets::{ButtonExt, ToastKind, Tone};
use gpui_kit::component::input::InputEvent;
use haskone_core::sites::{DOMAINS, valid_domain};

/// The custom domain's text box, open while the user types one.
const DOMAIN_BOX: &str = "stackDomain";

/// What the user typed as a domain, as the settings take it: trimmed,
/// lowercase, without a leading dot. None when it is not one a stack can
/// use.
fn typed_domain(text: &str) -> Option<String> {
    let domain = text.trim().trim_start_matches('.').to_ascii_lowercase();
    valid_domain(&domain).then_some(domain)
}

/// The picker's domains: the standard ones, then the current one when it
/// is a custom one; and which one is current.
fn domain_choices(current: &str) -> (Vec<String>, Option<usize>) {
    let mut choices: Vec<String> = DOMAINS.iter().map(|d| (*d).to_owned()).collect();
    if !current.is_empty() && !choices.iter().any(|d| d == current) {
        choices.push(current.to_owned());
    }
    let at = choices.iter().position(|d| d == current);
    (choices, at)
}

/// What the card knows of the stack.
pub(super) struct LocalDomain<'a> {
    /// Whether the hosts file lists every project's name.
    pub on: bool,
    pub domain: &'a str,
    /// Whether HTTPS is on (a port set).
    pub https: bool,
    /// `DevStackView::https_trusted`.
    pub trusted: Option<bool>,
}

impl Desktop {
    fn stack_waiting(&self, name: &str) -> bool {
        self.pending
            .values()
            .any(|pending| matches!(pending.command, PendingCommand::Unit(n) if n == name))
    }

    /// Opens the custom domain's text box, holding `current` when it is a
    /// custom one; Enter uses what was typed.
    fn stack_domain_edit(&mut self, current: &str, window: &mut Window, cx: &mut Context<Self>) {
        let start = if DOMAINS.contains(&current) {
            ""
        } else {
            current
        };
        self.form(DOMAIN_BOX, start, window, cx);
        let Some(input) = self.overlay.forms.get(DOMAIN_BOX).cloned() else {
            return;
        };
        input.update(cx, |state, cx| state.focus(window, cx));
        self.overlay.input_subscriptions.push(cx.subscribe_in(
            &input,
            window,
            |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.stack_domain_use(window, cx);
                }
            },
        ));
        cx.notify();
    }

    /// Sets the typed domain, or says why it cannot be one.
    fn stack_domain_use(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(input) = self.overlay.forms.get(DOMAIN_BOX).cloned() else {
            return;
        };
        let text = input.read(cx).value().to_string();
        let Some(domain) = typed_domain(&text) else {
            self.notify_toast(ToastKind::Error, label("stack.localDomain.invalid"));
            cx.notify();
            return;
        };
        self.overlay.forms.remove(DOMAIN_BOX);
        self.request(
            AppCommand::DevStackSet {
                setting: "domain".to_owned(),
                value: domain,
            },
            None,
            RequestMeta::default(),
            window,
            cx,
        );
        cx.notify();
    }

    /// The domain picker, or the custom domain's box while it is open.
    fn stack_domain_picker(
        &self,
        domain: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        if let Some(input) = self.overlay.forms.get(DOMAIN_BOX) {
            let field = div()
                .w(px(180.))
                .child(self.text_field(
                    input,
                    widgets::input(input),
                    label("stack.localDomain.customHint").into(),
                    true,
                    window,
                    cx,
                ))
                .into_any_element();
            let use_it = self
                .btn(
                    "stack-local-domain-use",
                    label("stack.localDomain.use"),
                    Some("CheckIcon"),
                    Tone::Accent,
                )
                .on_click(cx.listener(|this, _, window, cx| this.stack_domain_use(window, cx)))
                .into_any_element();
            let cancel = self
                .btn(
                    "stack-local-domain-cancel",
                    label("common.cancel"),
                    Some("CloseIcon"),
                    Tone::Plain,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.overlay.forms.remove(DOMAIN_BOX);
                    cx.notify();
                }))
                .into_any_element();
            return vec![field, use_it, cancel];
        }
        let (choices, at) = domain_choices(domain);
        let mut options: Vec<String> = choices.iter().map(|d| format!(".{d}")).collect();
        options.push(label("stack.localDomain.custom"));
        let current = domain.to_owned();
        vec![self.select(
            "stack-local-domain",
            label("stack.localDomain.title"),
            options,
            at,
            false,
            move |this, picked, window, cx| {
                if Some(picked) == at {
                    return;
                }
                let Some(domain) = choices.get(picked) else {
                    // The last option, Custom….
                    this.stack_domain_edit(&current, window, cx);
                    return;
                };
                this.request(
                    AppCommand::DevStackSet {
                        setting: "domain".to_owned(),
                        value: domain.clone(),
                    },
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                );
            },
            cx,
        )]
    }

    /// The hosts file's control: a pill when every name is in (one that
    /// also says HTTPS when browsers trust it, so the row has one state),
    /// else the button that adds them.
    fn stack_hosts_control(&self, on: bool, https: bool, cx: &mut Context<Self>) -> AnyElement {
        if on {
            let text = if https {
                "stack.localDomain.activeHttps"
            } else {
                "stack.localDomain.active"
            };
            return self.state_pill(label(text), "ok");
        }
        let asking = self.stack_waiting("dev_stack_hosts");
        self.btn(
            "stack-local-domain-on",
            label("stack.localDomain.turnOn"),
            Some("ShieldCheckIcon"),
            if asking { Tone::Plain } else { Tone::Accent },
        )
        .inert_dimmed(asking)
        .on_click(cx.listener(|this, _, window, cx| {
            this.notify_toast(ToastKind::Info, label("stack.localDomain.asking"));
            this.request(
                AppCommand::DevStackHosts,
                None,
                RequestMeta::default(),
                window,
                cx,
            );
            cx.notify();
        }))
        .into_any_element()
    }

    /// HTTPS's control: turn it on, then trust the certificate authority,
    /// then a pill. None while the authority is still to be made (the
    /// server's next start makes it; the description says so).
    fn stack_https_control(
        &self,
        card: &LocalDomain,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !card.https {
            let setting = self.stack_waiting("dev_stack_set");
            return Some(
                self.btn(
                    "stack-local-domain-https",
                    label("stack.localDomain.httpsOn"),
                    Some("LockIcon"),
                    Tone::Plain,
                )
                .inert_dimmed(setting)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.request(
                        AppCommand::DevStackSet {
                            setting: "https-port".to_owned(),
                            value: "443".to_owned(),
                        },
                        None,
                        RequestMeta::default(),
                        window,
                        cx,
                    );
                }))
                .into_any_element(),
            );
        }
        match card.trusted? {
            // Said by the hosts file's pill ("On, with HTTPS"); while the
            // names are off, a pill beside Turn on would read as if the
            // domain worked: the description says what does.
            true => None,
            false => {
                let asking = self.stack_waiting("dev_stack_trust");
                // The accent goes to one step at a time: the hosts file's
                // first, while its names are still to be added.
                let lead = card.on && !asking;
                Some(
                    self.btn(
                        "stack-local-domain-trust",
                        label("stack.localDomain.trust"),
                        Some("LockIcon"),
                        if lead { Tone::Accent } else { Tone::Plain },
                    )
                    .inert_dimmed(asking)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.notify_toast(ToastKind::Info, label("stack.localDomain.trustAsking"));
                        this.request(
                            AppCommand::DevStackTrust,
                            None,
                            RequestMeta::default(),
                            window,
                            cx,
                        );
                        cx.notify();
                    }))
                    .into_any_element(),
                )
            }
        }
    }

    pub(super) fn stack_local_domain(
        &self,
        card: LocalDomain,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Vec<String>) {
        let title = label("stack.localDomain.title");
        let domain = card.domain.to_owned();
        let names = if card.on {
            tr!("stack.localDomain.on", domain = domain.clone())
        } else {
            tr!("stack.localDomain.off", domain = domain.clone())
        };
        let https = match (card.https, card.trusted) {
            (false, _) => label("stack.localDomain.httpsOff"),
            (true, None) => label("stack.localDomain.httpsNext"),
            (true, Some(false)) => label("stack.localDomain.httpsUntrusted"),
            (true, Some(true)) if card.on => {
                tr!("stack.localDomain.httpsTrusted", domain = domain.clone())
            }
            (true, Some(true)) => tr!("stack.localDomain.httpsReady", domain = domain.clone()),
        };
        let mut controls = self.stack_domain_picker(card.domain, window, cx);
        if !self.overlay.forms.contains_key(DOMAIN_BOX) {
            let https = card.https && card.trusted == Some(true);
            controls.push(self.stack_hosts_control(card.on, https, cx));
            controls.extend(self.stack_https_control(&card, cx));
        }
        // Tests scroll to the card by this anchor (`reveal`).
        let shown = div()
            .relative()
            .flex()
            .flex_col()
            .child(crate::frontend::layout::anchor_probe(
                "stack-local-domain",
                self.nav.anchors.clone(),
            ))
            .child(names.clone())
            .child(https.clone())
            .into_any_element();
        let element = self.setting(
            "stack-local-domain",
            self.glyph("GlobeIcon"),
            title.clone(),
            Some(shown),
            None,
            controls,
        );
        (element, vec![title, names, https, format!(".{domain}")])
    }
}

#[cfg(test)]
mod tests {
    use super::{domain_choices, typed_domain};

    #[test]
    fn a_typed_domain_is_tidied_and_checked() {
        assert_eq!(typed_domain(" .Acme ").as_deref(), Some("acme"));
        assert_eq!(typed_domain("shop.test").as_deref(), Some("shop.test"));
        assert_eq!(typed_domain(".dev"), None);
        assert_eq!(typed_domain(""), None);
    }

    #[test]
    fn a_custom_domain_joins_the_choices() {
        let (choices, at) = domain_choices("internal");
        assert_eq!(choices.len(), 3);
        assert_eq!(at, Some(1));
        let (choices, at) = domain_choices("acme");
        assert_eq!(choices.last().map(String::as_str), Some("acme"));
        assert_eq!(at, Some(3));
    }
}
