//! hask's model picker: a button in the message box that names the model
//! asked, and the list it opens above the box, with a search, a choice by
//! cost, and the models that several providers serve as one entry each (the
//! router tries every provider).

use super::ai_models::ModelPick;
use super::*;
use crate::dev_page::{ModelKind, RouterModel};
use crate::frontend::layout::anchor_probe;
use crate::frontend::widgets::{self, ButtonExt, Tone};
use argus_view_logic::section_search;
use gpui_kit::base::input::{MoveDown, MoveUp};
use gpui_kit::component::input::InputEvent;
use haskone_core::model_names;

const FIND_BOX: &str = "aiChatFind";
const BUTTON: &str = "ai-chat-model";
/// How many models the list draws at first: a router can offer hundreds.
const MOST: usize = 60;

/// What the picker remembers while the page shows.
#[derive(Default)]
pub(in crate::frontend) struct ChatPicker {
    pub open: bool,
    pick: ModelPick,
    /// The entry the arrow keys are at; 0 is Automatic.
    at: usize,
    /// Entries drawn beyond the first [`MOST`], as asked for.
    more: usize,
    scroll: ScrollHandle,
}

/// A model that can answer now, whoever serves it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Offer {
    pub model: String,
    pub name: String,
    /// The providers' ids, in the router's order.
    pub providers: Vec<String>,
    pub free: bool,
    pub paid: bool,
    /// Some provider runs it in the cloud, or this computer does.
    pub cloud: bool,
    pub local: bool,
    /// Only volunteers' computers run it.
    pub volunteers: bool,
    /// Some provider lets it see pictures.
    pub sees: bool,
}

/// The chat models that can answer, volunteers' last.
pub(super) fn offers(models: &[RouterModel]) -> Vec<Offer> {
    let mut offers: Vec<Offer> = Vec::new();
    let usable = models
        .iter()
        .filter(|m| m.kind == ModelKind::Chat && m.enabled && m.keys > 0 && !m.retired);
    for model in usable {
        let cost = model.cost();
        if let Some(known) = offers.iter_mut().find(|o| o.model == model.model) {
            known.free |= cost.free;
            known.paid |= cost.paid;
            known.cloud |= !model.local();
            known.local |= model.local();
            known.volunteers &= model.volunteers();
            known.sees |= model.vision;
            if !known.providers.contains(&model.provider) {
                known.providers.push(model.provider.clone());
            }
            continue;
        }
        offers.push(Offer {
            model: model.model.clone(),
            name: model.name.clone(),
            providers: vec![model.provider.clone()],
            free: cost.free,
            paid: cost.paid,
            cloud: !model.local(),
            local: model.local(),
            volunteers: model.volunteers(),
            sees: model.vision,
        });
    }
    // Stable: the router's order stays within each part.
    offers.sort_by_key(|o| o.volunteers);
    offers
}

impl Desktop {
    /// The model asked: the one chosen while it can still answer; none when
    /// the router picks.
    pub(super) fn ai_chat_model(&self) -> Option<Offer> {
        let chosen = &self.nav.ai_router.model;
        if chosen.is_empty() {
            return None;
        }
        let look = self.ai_look()?;
        offers(&look.models)
            .into_iter()
            .find(|o| o.model == *chosen)
    }

    fn ai_picker_box(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay.forms.contains_key(FIND_BOX) {
            return;
        }
        self.form(FIND_BOX, "", window, cx);
        let Some(input) = self.overlay.forms.get(FIND_BOX).cloned() else {
            return;
        };
        cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => {
                let at = this.nav.ai_router.picker.at;
                let model = match at.checked_sub(1) {
                    Some(at) => this.ai_picker_shown(cx).get(at).map(|o| o.model.clone()),
                    None => Some(String::new()),
                };
                if let Some(model) = model {
                    this.ai_picker_take(model, window, cx);
                }
            }
            InputEvent::Change => {
                // The first match is what Enter takes.
                let found = !this.ai_picker_query(cx).is_empty();
                let picker = &mut this.nav.ai_router.picker;
                picker.at = usize::from(found);
                picker.more = 0;
                picker.scroll.scroll_to_item(0);
                cx.notify();
            }
            _ => {}
        })
        .detach();
    }

    fn ai_picker_query(&self, cx: &App) -> Vec<String> {
        let text = self.overlay.forms.get(FIND_BOX);
        text.map_or_else(Vec::new, |input| {
            section_search::parse_query(&input.read(cx).value())
        })
    }

    /// The models the list holds for the search and the choice by cost.
    fn ai_picker_shown(&self, cx: &App) -> Vec<Offer> {
        let tokens = self.ai_picker_query(cx);
        let pick = self.nav.ai_router.picker.pick;
        let models = self.ai_look().map_or(&[][..], |look| &look.models);
        offers(models)
            .into_iter()
            .filter(|o| match pick {
                ModelPick::All => true,
                ModelPick::Cloud => o.cloud,
                ModelPick::Local => o.local,
                ModelPick::Free => o.free,
                ModelPick::Paid => o.paid,
            })
            .filter(|o| {
                let mut terms = vec![o.name.clone(), o.model.clone()];
                terms.extend(o.providers.iter().map(|id| self.ai_provider_name(id)));
                section_search::card_matches(&tokens, "", &terms)
            })
            .collect()
    }

    fn ai_picker_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ai_picker_box(window, cx);
        self.nav.ai_router.picker.open = true;
        if let Some(input) = self.overlay.forms.get(FIND_BOX).cloned() {
            input.update(cx, |state, cx| {
                state.set_value("", window, cx);
                state.focus(window, cx);
            });
        }
        // At the model in use.
        let chosen = self.ai_chat_model().map(|o| o.model);
        let at = chosen
            .and_then(|model| {
                let shown = self.ai_picker_shown(cx);
                shown.iter().position(|o| o.model == model)
            })
            .map_or(0, |at| at + 1);
        let picker = &mut self.nav.ai_router.picker;
        picker.at = at;
        picker.more = (at + 1).saturating_sub(MOST);
        picker.scroll.scroll_to_item(at);
        cx.notify();
    }

    pub(super) fn ai_picker_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.nav.ai_router.picker.open = false;
        if let Some(input) = &self.nav.ai_router.chat_box {
            input.update(cx, |state, cx| state.focus(window, cx));
        }
        cx.notify();
    }

    fn ai_picker_take(&mut self, model: String, window: &mut Window, cx: &mut Context<Self>) {
        self.nav.ai_router.model = model;
        self.ai_picker_close(window, cx);
    }

    fn ai_picker_step(&mut self, down: bool, cx: &mut Context<Self>) {
        let last = self.ai_picker_shown(cx).len();
        let picker = &mut self.nav.ai_router.picker;
        let last = last.min(MOST + picker.more);
        picker.at = if down {
            (picker.at + 1).min(last)
        } else {
            picker.at.saturating_sub(1)
        };
        picker.scroll.scroll_to_item(picker.at);
        cx.notify();
    }

    fn ai_model_logo(&self, model: &str) -> AnyElement {
        self.stack_logo(model_names::family_logo(model), "ChipIcon")
    }

    /// The button in the message box: the model asked and a chevron.
    pub(super) fn ai_picker_button(&self, ready: bool, cx: &mut Context<Self>) -> AnyElement {
        let p = self.nav.palette;
        let open = self.nav.ai_router.picker.open;
        let offer = self.ai_chat_model();
        let (mark, name) = match &offer {
            Some(offer) => (self.ai_model_logo(&offer.model), offer.name.clone()),
            None => (
                widgets::logo(16.).into_any_element(),
                label("stack.ai.talk.auto"),
            ),
        };
        self.btn(BUTTON, SharedString::default(), None, Tone::Ghost)
            .min_w_0()
            .max_w(px(280.))
            .flex_shrink(1.)
            .px(px(8.))
            .gap(px(8.))
            .when(open, |b| b.bg(p.hover))
            .accessibility_label(format!("{}: {name}", label("stack.ai.talk.model")))
            .child(mark)
            .child(div().min_w_0().truncate().child(name))
            .child(icon("ChevronDown", p.muted).size(px(14.)))
            .child(anchor_probe(BUTTON, self.nav.anchors.clone()))
            .inert_dimmed(!ready)
            .on_click(cx.listener(|this, _, window, cx| {
                if this.nav.ai_router.picker.open {
                    this.ai_picker_close(window, cx);
                } else {
                    this.ai_picker_open(window, cx);
                }
            }))
            .into_any_element()
    }

    /// The list, over the message box; nothing while it is closed.
    pub(super) fn ai_picker_list(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let picker = &self.nav.ai_router.picker;
        let find = self.overlay.forms.get(FIND_BOX)?;
        if !picker.open {
            return None;
        }
        let p = self.nav.palette;
        let shown = self.ai_picker_shown(cx);
        let chosen = self.ai_chat_model().map(|o| o.model);
        let most = MOST + picker.more;
        let left = shown.len().saturating_sub(most);
        let mut rows = vec![self.ai_picker_row(
            0,
            widgets::logo(18.).into_any_element(),
            label("stack.ai.talk.auto"),
            tr!(
                "stack.ai.talk.autoNote",
                router = haskone_core::catalog::ai_router_name()
            ),
            String::new(),
            chosen.is_none(),
            String::new(),
            cx,
        )];
        for (at, offer) in shown.iter().take(most).enumerate() {
            let about = if offer.volunteers {
                label("stack.ai.routed.volunteers")
            } else {
                let names: Vec<String> = offer
                    .providers
                    .iter()
                    .map(|id| self.ai_provider_name(id))
                    .collect();
                names.join(", ")
            };
            let cost = label(match (offer.free, offer.paid) {
                (true, true) => "stack.ai.routed.cost.both",
                (false, true) => "stack.ai.routed.cost.paid",
                _ => "stack.ai.routed.cost.free",
            });
            rows.push(self.ai_picker_row(
                at + 1,
                self.ai_model_logo(&offer.model),
                offer.name.clone(),
                about,
                cost,
                chosen.as_ref() == Some(&offer.model),
                offer.model.clone(),
                cx,
            ));
        }
        if shown.is_empty() {
            rows.push(
                div()
                    .px(px(10.))
                    .py(px(12.))
                    .text_color(p.muted)
                    .child(label("stack.ai.routed.cost.none"))
                    .into_any_element(),
            );
        }
        if left > 0 {
            rows.push(
                self.btn_small(
                    "ai-chat-more",
                    tr!(
                        "stack.ai.routed.more",
                        count = theme::count(left.min(MOST) as f64)
                    ),
                    None,
                    Tone::Ghost,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.nav.ai_router.picker.more += MOST;
                    cx.notify();
                }))
                .into_any_element(),
            );
        }
        let costs = ModelPick::ALL
            .into_iter()
            .map(|pick| (pick, pick.name()))
            .collect();
        let by_cost = self.desk_choice(
            "ai-chat-cost",
            costs,
            &picker.pick,
            |this, pick, _, _| {
                let picker = &mut this.nav.ai_router.picker;
                (picker.pick, picker.at, picker.more) = (pick, 0, 0);
                picker.scroll.scroll_to_item(0);
            },
            cx,
        );
        // What is over the box, less the tabs and the title bar.
        let tall = (f32::from(window.viewport_size().height) - 300.).clamp(180., 420.);
        let anchors = self.nav.anchors.clone();
        let panel = div()
            .id("ai-chat-models")
            .absolute()
            .bottom(relative(1.))
            .left_0()
            .mb(px(6.))
            .w_full()
            .max_w(px(520.))
            .max_h(px(tall))
            .flex()
            .flex_col()
            .rounded(px(10.))
            .border_1()
            .border_color(p.stroke_strong)
            .bg(widgets::solid(p.flyout))
            .shadow(widgets::flyout_shadow(p.dark))
            .overflow_hidden()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down_out(cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                // The button closes it itself.
                let own = anchors.borrow().get(BUTTON).copied();
                if own.is_none_or(|b| !b.contains(&event.position)) {
                    this.nav.ai_router.picker.open = false;
                    cx.notify();
                }
            }))
            .capture_action(cx.listener(|this, _: &MoveUp, _, cx| {
                this.ai_picker_step(false, cx);
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|this, _: &MoveDown, _, cx| {
                this.ai_picker_step(true, cx);
                cx.stop_propagation();
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    this.ai_picker_close(window, cx);
                    cx.stop_propagation();
                }
            }))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .p(px(8.))
                    .border_b_1()
                    .border_color(p.stroke)
                    .child(div().flex_1().min_w(px(160.)).child(self.text_field(
                        find,
                        widgets::input(find),
                        label("stack.ai.talk.find").into(),
                        true,
                        window,
                        cx,
                    )))
                    .child(by_cost),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id("ai-chat-models-list")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&picker.scroll)
                            .p(px(4.))
                            .pr(px(4. + scrollbar::SIZE))
                            .children(rows),
                    )
                    .child(scrollbar::scrollbar(
                        "ai-chat-models-scrollbar",
                        &picker.scroll,
                        p.dark,
                    )),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .p(px(6.))
                    .border_t_1()
                    .border_color(p.stroke)
                    .child(
                        self.btn_small(
                            "ai-chat-manage",
                            label("stack.ai.talk.manage"),
                            Some("LayersIcon"),
                            Tone::Ghost,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.nav.ai_router.picker.open = false;
                            this.nav.ai_router.kind = ModelKind::Chat;
                            this.nav.ai_router.pick = ModelPick::All;
                            this.desk_open("ai", "models", cx);
                            this.act(FrontendAction::Page(Page::Ai), window, cx);
                        })),
                    ),
            );
        Some(panel.into_any_element())
    }

    #[allow(clippy::too_many_arguments)]
    fn ai_picker_row(
        &self,
        at: usize,
        mark: AnyElement,
        name: String,
        about: String,
        cost: String,
        chosen: bool,
        model: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let id = SharedString::from(format!("ai-chat-offer-{at}"));
        let lit = self.nav.ai_router.picker.at == at;
        gpui_kit::base::Button::new(id.clone())
            .relative()
            .w_full()
            .px(px(10.))
            .py(px(6.))
            .gap(px(10.))
            .justify_start()
            .rounded(px(6.))
            .line_height(theme::line_height())
            .text_color(p.ink)
            .when(lit, |b| b.bg(p.hover))
            .when(!lit, |b| b.hover(move |s| s.bg(p.hover)))
            .accessibility_label(name.clone())
            .child(
                div()
                    .size(px(20.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(mark),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(div().max_w_full().truncate().child(name))
                    .child(
                        div()
                            .max_w_full()
                            .truncate()
                            .text_size(theme::font(12.))
                            .text_color(p.muted)
                            .child(about),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(theme::font(12.))
                    .text_color(p.muted)
                    .child(cost),
            )
            .child(div().size(px(16.)).flex_shrink_0().when(chosen, |d| {
                d.child(icon("CheckIcon", p.accent).size(px(16.)))
            }))
            .child(anchor_probe(id, self.nav.anchors.clone()))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.ai_picker_take(model.clone(), window, cx);
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::offers;
    use crate::dev_page::{ModelKind, RouterModel};

    fn model(model: &str, provider: &str) -> RouterModel {
        RouterModel {
            kind: ModelKind::Chat,
            name: model.to_uppercase(),
            model: model.into(),
            provider: provider.into(),
            enabled: true,
            keys: 1,
            ..RouterModel::default()
        }
    }

    #[test]
    fn a_model_of_several_providers_is_one_offer() {
        let found = offers(&[
            model("tiny", "aihorde"),
            model("llama", "aihorde"),
            model("llama", "groq"),
            model("llama", "groq"),
        ]);
        let names: Vec<&str> = found.iter().map(|o| o.model.as_str()).collect();
        assert_eq!(names, ["llama", "tiny"], "volunteers' own come last");
        assert_eq!(found[0].providers, ["aihorde", "groq"]);
        assert!(!found[0].volunteers && found[1].volunteers);
        assert!(found[0].free && found[0].paid);
    }

    #[test]
    fn only_models_that_can_answer_are_offered() {
        let off = RouterModel {
            enabled: false,
            ..model("off", "groq")
        };
        let keyless = RouterModel {
            keys: 0,
            ..model("keyless", "groq")
        };
        let picture = RouterModel {
            kind: ModelKind::Image,
            ..model("picture", "groq")
        };
        let retired = RouterModel {
            retired: true,
            ..model("retired", "groq")
        };
        assert!(offers(&[off, keyless, picture, retired]).is_empty());
    }
}
