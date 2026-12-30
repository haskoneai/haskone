//! The Intelligence page's Keys tab: the key and address apps use for the
//! AI router, the providers with a key and how each stands, and all the
//! others to add one for. A key typed here goes to the router and nowhere
//! else, in a box that hides it; the router shows it masked after that.

use super::desk::{DeskCell, DeskColumn, DeskGroup, DeskPane, DeskRow};
use super::*;
use crate::app_command::{AppCommand, RequestMeta};
use crate::commands::DevStackTarget;
use crate::dev_page::{RouterChange, RouterKey, RouterLook, RouterProvider};
use crate::frontend::widgets::{self, ButtonExt, Tone};
use haskone_core::ai_router::CUSTOM;

/// The box a provider's key is typed into, one per provider so that a key
/// never shows up in another's.
fn key_box(provider: &str) -> String {
    format!("aiKey:{provider}")
}

pub(super) fn provider_key(id: &str) -> String {
    format!("provider:{id}")
}

fn row_key(key: &RouterKey) -> String {
    format!("key:{}", key.id)
}

/// How a key stands, as a text and a tone.
fn standing(key: &RouterKey) -> (&'static str, &'static str) {
    if !key.enabled {
        return ("stack.ai.off", "off");
    }
    match key.status.as_str() {
        "healthy" => ("stack.ai.keys.state.healthy", "ok"),
        "rate_limited" => ("stack.ai.keys.state.limited", "warn"),
        "invalid" => ("stack.ai.keys.state.invalid", "danger"),
        "error" => ("stack.ai.keys.state.error", "warn"),
        _ => ("stack.ai.keys.state.unknown", "off"),
    }
}

/// An endpoint on this computer is a local model server haskone linked.
fn linked_here(key: &RouterKey) -> bool {
    key.provider == CUSTOM && key.address.starts_with("http://127.0.0.1")
}

/// The providers without a key, those for models or for web search.
fn without_key(look: &RouterLook, search: bool) -> Vec<&RouterProvider> {
    look.providers
        .iter()
        .filter(|p| p.search == search && !look.keys.iter().any(|k| k.provider == p.id))
        .collect()
}

impl Desktop {
    /// The box for the provider selected, made when its pane first shows
    /// and dropped, with what was typed, when another is selected.
    fn ai_key_box(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let selected = self.desk("ai").selected.clone().unwrap_or_default();
        let wanted = self.ai_look().and_then(|look| {
            let id = match selected.strip_prefix("key:") {
                Some(id) => {
                    let key = look.keys.iter().find(|k| k.id.to_string() == id)?;
                    // An endpoint is added with its address, on the web page.
                    (key.provider != CUSTOM).then_some(key.provider.as_str())?
                }
                None => selected.strip_prefix("provider:")?,
            };
            Some(key_box(id))
        });
        self.overlay.forms.retain(|name, _| {
            !name.starts_with("aiKey:") || Some(name.as_ref()) == wanted.as_deref()
        });
        let Some(name) = wanted.filter(|name| !self.overlay.forms.contains_key(name.as_str()))
        else {
            return;
        };
        self.form(&name, "", window, cx);
        if let Some(input) = self.overlay.forms.get(name.as_str()) {
            input.update(cx, |state, cx| state.set_masked(true, window, cx));
        }
    }

    pub(super) fn ai_keys_table(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.ai_key_box(window, cx);
        self.ai_endpoint_boxes(window, cx);
        let missing = self.ai_router_missing();
        let changing = self.ai_router_changing();
        let selected = self.desk("ai").selected.clone().unwrap_or_default();
        let pick = self.ai_model_pick(cx);
        let (mut above, mut groups, mut pane) = (
            vec![div().flex().child(pick).into_any_element()],
            Vec::new(),
            None,
        );
        match self.ai_look() {
            None => groups.push(DeskGroup {
                title: label("stack.ai.keys.yours"),
                rows: Vec::new(),
                controls: Vec::new(),
                empty: missing,
            }),
            Some(look) => {
                above.push(self.ai_app_key(look, changing, cx));
                let of = |custom: bool| {
                    look.keys
                        .iter()
                        .filter(move |k| (k.provider == CUSTOM) == custom)
                };
                let mut yours = Vec::new();
                for key in of(false) {
                    yours.push(self.ai_key_row(key, changing, window, cx));
                }
                groups.push(DeskGroup {
                    title: label("stack.ai.keys.yours"),
                    rows: yours,
                    controls: Vec::new(),
                    empty: label("stack.ai.keys.none"),
                });
                let mut endpoints = Vec::new();
                for key in of(true) {
                    endpoints.push(self.ai_key_row(key, changing, window, cx));
                }
                groups.push(DeskGroup {
                    title: label("stack.ai.keys.endpoints"),
                    rows: endpoints,
                    controls: vec![self.ai_endpoint_add(cx)],
                    empty: label("stack.ai.keys.own.none"),
                });
                for (title, search) in [("models", false), ("search", true)] {
                    let rows: Vec<DeskRow> = without_key(look, search)
                        .into_iter()
                        .map(|p| self.ai_provider_row(p, cx))
                        .collect();
                    if !rows.is_empty() {
                        groups.push(DeskGroup {
                            title: label(&format!("stack.ai.keys.{title}")),
                            rows,
                            controls: Vec::new(),
                            empty: String::new(),
                        });
                    }
                }
                pane = if selected == super::ai_endpoint::NEW {
                    Some(self.ai_endpoint_pane(changing, window, cx))
                } else if let Some(key) = look.keys.iter().find(|k| row_key(k) == selected) {
                    Some(self.ai_key_pane(key, look, changing, window, cx))
                } else {
                    let mut providers = look.providers.iter();
                    providers
                        .find(|p| provider_key(&p.id) == selected)
                        .map(|p| self.ai_provider_pane(p, changing, window, cx))
                };
            }
        }
        let column = |name: String, width, figures, least| DeskColumn {
            name,
            width,
            figures,
            least,
        };
        let columns = vec![
            column(label("stack.ai.keys.key"), Some(170.), false, 760.),
            column(label("stack.ai.keys.month"), Some(100.), true, 860.),
            column(label("common.status"), Some(150.), false, 520.),
            column(label("stack.ai.routed.use"), Some(110.), true, 0.),
        ];
        self.desk_table("ai", above, columns, groups, pane, window, cx)
    }

    /// The key and address apps use.
    fn ai_app_key(&self, look: &RouterLook, changing: bool, cx: &mut Context<Self>) -> AnyElement {
        let p = self.nav.palette;
        let api = self
            .held
            .dev_stack
            .get()
            .and_then(|v| v.ai.iter().flatten().find(|g| g.router));
        let copy = self
            .btn_small(
                "ai-app-key-copy",
                label("stack.ai.keys.copy"),
                Some("CopyIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.request(
                    AppCommand::DevAiRouterKey,
                    None,
                    RequestMeta::default(),
                    window,
                    cx,
                );
            }));
        let new = self
            .btn_small(
                "ai-app-key-new",
                label("stack.ai.keys.new"),
                Some("RefreshIcon"),
                Tone::Plain,
            )
            .inert_dimmed(changing)
            .on_click(cx.listener(|this, _, window, cx| {
                this.ask(
                    label("stack.ai.keys.newTitle"),
                    label("stack.ai.keys.newAsk"),
                    label("stack.ai.keys.new"),
                    true,
                    |this, window, cx| this.ai_router_do(RouterChange::NewAppKey, window, cx),
                    window,
                    cx,
                )
            }));
        let address = api.map(|gateway| self.ai_copy_address("ai-app-key-address", gateway, cx));
        let note = api.map(|g| tr!("stack.ai.keys.appKeyNote", api = g.api.clone()));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.))
            .px(px(14.))
            .py(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .child(icon("KeyIcon", p.accent).size(px(18.)))
            .child(
                div()
                    .flex_1()
                    .min_w(px(260.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_x(px(10.))
                            .child(
                                div()
                                    .font_weight(theme::LABEL_WEIGHT)
                                    .child(label("stack.ai.keys.appKey")),
                            )
                            .child(look.app_key.clone()),
                    )
                    .child(
                        div()
                            .text_size(theme::font(12.))
                            .text_color(p.muted)
                            .children(note),
                    ),
            )
            .child(copy)
            .children(address)
            .child(new)
            .into_any_element()
    }

    /// Over the tab: every key checked at once, and the providers that need
    /// none turned on.
    pub(super) fn ai_keys_actions(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(look) = self.ai_look() else {
            return Vec::new();
        };
        let changing = self.ai_router_changing();
        let mut buttons = Vec::new();
        if !look.free.is_empty() {
            let names = look.free.join(", ");
            let count = look.free.len();
            buttons.push(
                self.btn(
                    "ai-keys-free",
                    tr!("stack.ai.keys.free", count = count),
                    Some("PlusIcon"),
                    Tone::Plain,
                )
                .inert_dimmed(changing)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ask(
                        label("stack.ai.keys.freeTitle"),
                        tr!("stack.ai.keys.freeAsk", list = names.clone()),
                        label("stack.ai.keys.freeYes"),
                        false,
                        |this, window, cx| this.ai_router_do(RouterChange::Free, window, cx),
                        window,
                        cx,
                    )
                }))
                .into_any_element(),
            );
        }
        if !look.keys.is_empty() {
            buttons.push(
                self.btn(
                    "ai-keys-check",
                    label("stack.ai.keys.checkAll"),
                    Some("RefreshIcon"),
                    Tone::Plain,
                )
                .inert_dimmed(changing)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.ai_router_do(RouterChange::CheckKeys, window, cx)
                }))
                .into_any_element(),
            );
        }
        buttons
    }

    fn ai_key_name(&self, key: &RouterKey) -> String {
        if !key.label.is_empty() && key.provider == CUSTOM {
            key.label.clone()
        } else if key.label.is_empty() {
            self.ai_provider_name(&key.provider)
        } else {
            format!("{} · {}", self.ai_provider_name(&key.provider), key.label)
        }
    }

    fn ai_key_icon(&self, key: &RouterKey) -> AnyElement {
        let look = self.ai_look();
        let provider = look.and_then(|look| look.providers.iter().find(|p| p.id == key.provider));
        provider.map_or_else(|| self.glyph("ServerIcon"), |p| self.ai_provider_icon(p))
    }

    /// What identifies the key: its masked form, or the endpoint's address.
    fn ai_key_shown(&self, key: &RouterKey) -> String {
        if key.keyless {
            label("stack.ai.keys.noNeed")
        } else if key.address.is_empty() {
            key.masked.clone()
        } else {
            key.address.clone()
        }
    }

    fn ai_key_row(
        &self,
        key: &RouterKey,
        changing: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> DeskRow {
        let name = self.ai_key_name(key);
        let (state, tone) = standing(key);
        let id = key.id;
        DeskRow {
            nested: false,
            key: row_key(key),
            icon: self.ai_key_icon(key),
            terms: vec![key.provider.clone(), key.label.clone(), key.address.clone()],
            cells: vec![
                DeskCell::text(self.ai_key_shown(key)),
                DeskCell::counted(
                    super::ai_activity::short_count(key.requests),
                    key.requests as f64,
                ),
                DeskCell::state(label(state), tone),
                DeskCell::buttons(self.toggle(
                    format!("ai-key-{id}"),
                    name.clone(),
                    key.enabled,
                    changing,
                    move |this, on, window, cx| {
                        this.ai_router_do(RouterChange::Key { id, on }, window, cx)
                    },
                    window,
                    cx,
                )),
            ],
            name,
            button: None,
        }
    }

    fn ai_provider_row(&self, provider: &RouterProvider, cx: &mut Context<Self>) -> DeskRow {
        let id = provider.id.clone();
        let add = self
            .btn_small(
                SharedString::from(format!("ai-provider-add-{id}")),
                label(if provider.keyless {
                    "stack.ai.keys.freeYes"
                } else {
                    "stack.ai.keys.add"
                }),
                Some("PlusIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.desk_select("ai", Some(provider_key(&id)));
                cx.notify();
            }));
        let models = if provider.models > 0 {
            tr!("stack.ai.models", count = provider.models)
        } else {
            String::new()
        };
        DeskRow {
            nested: false,
            key: provider_key(&provider.id),
            icon: self.ai_provider_icon(provider),
            name: provider.name.clone(),
            terms: vec![provider.id.clone(), provider.note.clone()],
            cells: vec![
                if provider.keyless {
                    DeskCell::text(label("stack.ai.keys.noNeed"))
                } else {
                    DeskCell::none()
                },
                DeskCell::none(),
                DeskCell::counted(models, provider.models.into()),
                DeskCell::buttons(add.into_any_element()),
            ],
            button: None,
        }
    }

    /// The box for a key, with Save and the page that makes one.
    fn ai_key_form(
        &self,
        provider: &RouterProvider,
        changing: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Vec<AnyElement>> {
        let name = key_box(&provider.id);
        let input = self.overlay.forms.get(name.as_str())?;
        let field = self.text_field(
            input,
            widgets::input(input),
            tr!("stack.ai.keys.hint", provider = provider.name.clone()).into(),
            true,
            window,
            cx,
        );
        let id = provider.id.clone();
        let keyless = provider.keyless;
        let save = self
            .btn_small(
                "ai-key-save",
                label("stack.ai.keys.save"),
                Some("CheckIcon"),
                Tone::Accent,
            )
            .inert_dimmed(changing || (!keyless && input.read(cx).value().trim().is_empty()))
            .on_click(cx.listener(move |this, _, window, cx| {
                let Some(input) = this.overlay.forms.remove(name.as_str()) else {
                    return;
                };
                let key = input.read(cx).value().trim().to_owned();
                let provider = id.clone();
                this.desk_select("ai", None);
                this.ai_router_do(RouterChange::AddKey { provider, key }, window, cx);
            }));
        let mut buttons = vec![save.into_any_element()];
        if !provider.page.is_empty() {
            let page = provider.page.clone();
            buttons.push(
                self.btn_small(
                    "ai-key-get",
                    label("stack.ai.keys.get"),
                    Some("ExternalIcon"),
                    Tone::Plain,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.stack_open(DevStackTarget::Address(page.clone()), window, cx)
                }))
                .into_any_element(),
            );
        }
        let router = haskone_core::catalog::ai_router_name();
        Some(vec![
            field.into_any_element(),
            self.desk_buttons(buttons),
            self.ai_pane_note(tr!("stack.ai.keys.stored", router = router)),
        ])
    }

    fn ai_provider_pane(
        &self,
        provider: &RouterProvider,
        changing: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> DeskPane {
        let mut facts = Vec::new();
        if provider.models > 0 {
            let count = theme::count(provider.models.into());
            facts.push((label("stack.ai.tab.models"), count));
        }
        if !provider.note.is_empty() {
            facts.push((label("stack.ai.keys.terms"), provider.note.clone()));
        }
        let form = self.ai_key_form(provider, changing, window, cx);
        DeskPane {
            icon: self.ai_provider_icon(provider),
            name: provider.name.clone(),
            about: if provider.keyless {
                label("stack.ai.keys.noNeed")
            } else {
                String::new()
            },
            facts,
            more: form.unwrap_or_default(),
        }
    }

    fn ai_key_pane(
        &self,
        key: &RouterKey,
        look: &RouterLook,
        changing: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> DeskPane {
        let (state, _) = standing(key);
        let mut facts = vec![(label("common.status"), label(state))];
        if key.enabled && key.status != "healthy" && !key.error.is_empty() {
            facts.push((label("stack.ai.keys.reason"), key.error.clone()));
        }
        facts.push((
            label("stack.ai.keys.month"),
            tr!(
                "stack.ai.keys.used",
                requests = theme::count(key.requests as f64),
                tokens = super::ai_activity::short_count(key.tokens)
            ),
        ));
        let id = key.id;
        let mut buttons = vec![
            self.btn_small(
                "ai-key-check",
                label("stack.ai.keys.check"),
                Some("RefreshIcon"),
                Tone::Plain,
            )
            .inert_dimmed(changing)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.ai_router_do(RouterChange::CheckKey { id }, window, cx)
            }))
            .into_any_element(),
        ];
        if !linked_here(key) {
            let provider = self.ai_key_name(key);
            buttons.push(
                self.btn_small(
                    "ai-key-remove",
                    label("stack.ai.keys.remove"),
                    Some("TrashIcon"),
                    Tone::Plain,
                )
                .inert_dimmed(changing)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ask(
                        label("stack.ai.keys.removeTitle"),
                        tr!(
                            "stack.ai.keys.removeAsk",
                            router = haskone_core::catalog::ai_router_name(),
                            provider = provider.clone()
                        ),
                        label("stack.ai.keys.remove"),
                        true,
                        move |this, window, cx| {
                            this.ai_router_do(RouterChange::RemoveKey { id }, window, cx)
                        },
                        window,
                        cx,
                    )
                }))
                .into_any_element(),
            );
        }
        let mut more = vec![self.desk_buttons(buttons)];
        // Another key for the same provider spreads the requests over both.
        let provider = look.providers.iter().find(|p| p.id == key.provider);
        if let Some(form) = provider.and_then(|p| self.ai_key_form(p, changing, window, cx)) {
            more.push(self.ai_pane_note(label("stack.ai.keys.another")));
            more.extend(form);
        }
        DeskPane {
            icon: self.ai_key_icon(key),
            name: self.ai_key_name(key),
            about: self.ai_key_shown(key),
            facts,
            more,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{linked_here, standing, without_key};
    use crate::dev_page::{RouterKey, RouterLook, RouterProvider};

    fn key(provider: &str, status: &str, enabled: bool) -> RouterKey {
        RouterKey {
            provider: provider.into(),
            status: status.into(),
            enabled,
            ..RouterKey::default()
        }
    }

    #[test]
    fn a_key_that_is_off_says_so_whatever_its_last_check_said() {
        assert_eq!(standing(&key("groq", "healthy", true)).1, "ok");
        assert_eq!(standing(&key("groq", "invalid", false)).1, "off");
        assert_eq!(standing(&key("groq", "something-new", true)).1, "off");
    }

    #[test]
    fn a_provider_with_a_key_is_not_offered_again() {
        let provider = |id: &str, search| RouterProvider {
            id: id.into(),
            search,
            ..RouterProvider::default()
        };
        let look = RouterLook {
            providers: vec![
                provider("groq", false),
                provider("mistral", false),
                provider("tavily", true),
            ],
            keys: vec![key("groq", "healthy", true)],
            ..RouterLook::default()
        };
        assert_eq!(without_key(&look, false)[0].id, "mistral");
        assert_eq!(without_key(&look, true).len(), 1);
    }

    #[test]
    fn local_servers_are_told_from_other_endpoints() {
        let mut endpoint = key("custom", "healthy", true);
        endpoint.address = "http://127.0.0.1:31416/v1".into();
        assert!(linked_here(&endpoint));
        endpoint.address = "https://ai.contoso.com/v1".into();
        assert!(!linked_here(&endpoint));
    }
}
