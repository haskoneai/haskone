//! Adding a provider of the user's own on the Keys tab: OpenAI, Anthropic
//! and the like by name, or any address that answers as OpenAI's does, with
//! the user's key. The models can be typed; left empty, the router asks the
//! provider for its list (`haskone_core::ai_router::endpoint`).

use super::desk::DeskPane;
use super::*;
use crate::dev_page::RouterChange;
use crate::frontend::widgets::{ButtonExt, ToastKind, Tone};
use haskone_core::ai_router::endpoint::{self, BadAddress, KNOWN};

/// The row whose pane is the form.
pub(super) const NEW: &str = "endpoint:new";
const NAME: &str = "aiEndpoint:name";
const ADDRESS: &str = "aiEndpoint:address";
const KEY: &str = "aiEndpoint:key";
const MODELS: &str = "aiEndpoint:models";
const BOXES: [&str; 4] = [NAME, ADDRESS, KEY, MODELS];

impl Desktop {
    /// The form's boxes, made when its pane first shows and dropped, with
    /// the key typed, when it goes.
    pub(super) fn ai_endpoint_boxes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.desk("ai").selected.as_deref() != Some(NEW) {
            self.overlay
                .forms
                .retain(|name, _| !name.starts_with("aiEndpoint:"));
            return;
        }
        if self.overlay.forms.contains_key(ADDRESS) {
            return;
        }
        for name in BOXES {
            self.form(name, "", window, cx);
        }
        if let Some(input) = self.overlay.forms.get(KEY) {
            input.update(cx, |state, cx| state.set_masked(true, window, cx));
        }
    }

    pub(super) fn ai_endpoint_add(&self, cx: &mut Context<Self>) -> AnyElement {
        self.btn_small(
            "ai-endpoint-add",
            label("stack.ai.keys.own.add"),
            Some("PlusIcon"),
            Tone::Plain,
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.desk_select("ai", Some(NEW.to_owned()));
            cx.notify();
        }))
        .into_any_element()
    }

    fn ai_endpoint_text(&self, name: &str, cx: &App) -> String {
        self.overlay
            .forms
            .get(name)
            .map(|input| input.read(cx).value().trim().to_owned())
            .unwrap_or_default()
    }

    /// Fills the form for a provider of `KNOWN`; none empties it.
    fn ai_endpoint_known(
        &mut self,
        known: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (name, address, models) = known.map_or(("", "", ""), |at| KNOWN[at]);
        for (key, text) in [(NAME, name), (ADDRESS, address), (MODELS, models)] {
            if let Some(input) = self.overlay.forms.get(key) {
                input.update(cx, |state, cx| state.set_value(text, window, cx));
            }
        }
        cx.notify();
    }

    fn ai_endpoint_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let address = match endpoint::address(&self.ai_endpoint_text(ADDRESS, cx)) {
            Ok(address) => address,
            Err(why) => {
                let text = match why {
                    BadAddress::Form => "stack.ai.keys.own.badAddress",
                    BadAddress::Unencrypted => "stack.ai.keys.own.unencrypted",
                };
                self.notify_toast(ToastKind::Error, label(text));
                cx.notify();
                return;
            }
        };
        let change = RouterChange::AddEndpoint {
            address,
            name: self.ai_endpoint_text(NAME, cx),
            key: self.ai_endpoint_text(KEY, cx),
            models: endpoint::models(&self.ai_endpoint_text(MODELS, cx)),
        };
        self.desk_select("ai", None);
        self.ai_router_do(change, window, cx);
    }

    pub(super) fn ai_endpoint_pane(
        &self,
        changing: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> DeskPane {
        let p = self.nav.palette;
        let address = self.ai_endpoint_text(ADDRESS, cx);
        let known = KNOWN.iter().position(|(_, at, _)| *at == address);
        let mut choices: Vec<(Option<usize>, String)> = KNOWN
            .iter()
            .enumerate()
            .map(|(at, (name, ..))| (Some(at), (*name).to_owned()))
            .collect();
        choices.push((None, label("stack.ai.keys.own.other")));
        let choice = self.desk_choice(
            "ai-endpoint-known",
            choices,
            &known,
            |this, known, window, cx| this.ai_endpoint_known(known, window, cx),
            cx,
        );
        let mut more = vec![choice];
        for (key, title, hint) in [
            (ADDRESS, "address", "https://api.example.com/v1".to_owned()),
            (KEY, "key", String::new()),
            (NAME, "name", label("stack.ai.keys.own.optional")),
            (MODELS, "models", label("stack.ai.keys.own.allModels")),
        ] {
            let Some(input) = self.overlay.forms.get(key) else {
                continue;
            };
            let field =
                self.text_field(input, widgets::input(input), hint.into(), true, window, cx);
            more.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(theme::font(12.))
                            .text_color(p.muted)
                            .child(label(&format!("stack.ai.keys.own.{title}"))),
                    )
                    .child(field)
                    .into_any_element(),
            );
        }
        let save = self
            .btn_small(
                "ai-endpoint-save",
                label("stack.ai.keys.own.save"),
                Some("CheckIcon"),
                Tone::Accent,
            )
            .inert_dimmed(changing || address.is_empty())
            .on_click(cx.listener(|this, _, window, cx| this.ai_endpoint_save(window, cx)));
        more.push(self.desk_buttons(vec![save.into_any_element()]));
        more.push(self.ai_pane_note(label("stack.ai.keys.own.billed")));
        let router = haskone_core::catalog::ai_router_name();
        more.push(self.ai_pane_note(tr!("stack.ai.keys.stored", router = router)));
        DeskPane {
            icon: self.glyph("PlusIcon"),
            name: label("stack.ai.keys.own.title"),
            about: label("stack.ai.keys.own.desc"),
            facts: Vec::new(),
            more,
        }
    }
}
