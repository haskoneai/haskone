//! The Intelligence page's Models tab: what the AI router can route to, by
//! kind (chat, images, speech, embeddings, web search …), each to turn on
//! or off, and for chat how a model is picked. Models whose provider has no
//! key yet are listed apart, a click from adding one (`ai_keys`). The
//! choice over the list narrows it to cloud, free or paid models, or goes
//! to those on this computer, which `ai_local` lists and manages.

use super::desk::{DeskCell, DeskColumn, DeskGroup, DeskPane, DeskRow};
use super::*;
use crate::dev_page::{ModelKind, RouterChange, RouterModel};
use crate::frontend::logos;
use crate::frontend::widgets::{ButtonExt, Tone};
use haskone_core::ai_router::STRATEGIES;
use haskone_core::model_names;

/// Which models the tab lists, by where they run or what they cost. A
/// model with a free allowance that goes on at the provider's prices is
/// both free and paid.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::frontend) enum ModelPick {
    #[default]
    All,
    Cloud,
    Local,
    Free,
    Paid,
}

impl ModelPick {
    pub(super) const ALL: [ModelPick; 5] =
        [Self::All, Self::Cloud, Self::Local, Self::Free, Self::Paid];

    fn takes(self, model: &RouterModel) -> bool {
        match self {
            Self::All => true,
            Self::Cloud => !model.local(),
            Self::Local => model.local(),
            Self::Free => model.cost().free,
            Self::Paid => model.cost().paid,
        }
    }

    pub(super) fn name(self) -> String {
        label(match self {
            Self::All => "stack.ai.routed.cost.all",
            Self::Cloud => "stack.ai.routed.cost.cloud",
            Self::Local => "stack.ai.routed.cost.local",
            Self::Free => "stack.ai.routed.cost.free",
            Self::Paid => "stack.ai.routed.cost.paid",
        })
    }
}

/// What a model costs, in words.
fn cost_name(model: &RouterModel) -> String {
    let cost = model.cost();
    label(match (cost.free, cost.paid) {
        (true, true) => "stack.ai.routed.cost.both",
        (false, _) => "stack.ai.routed.cost.paid",
        _ => "stack.ai.routed.cost.free",
    })
}

fn model_key(model: &RouterModel) -> String {
    format!("routed:{}:{}", model.kind.id(), model.id)
}

fn kind_name(kind: ModelKind) -> String {
    label(&format!("stack.ai.routed.kind.{}", kind.id()))
}

/// Whether the router can use it now.
fn usable(model: &RouterModel) -> bool {
    model.keys > 0 && !model.retired
}

/// The kinds there are models of, each with how many can be used.
fn kinds(models: &[RouterModel]) -> Vec<(ModelKind, usize)> {
    ModelKind::ALL
        .into_iter()
        .filter(|kind| models.iter().any(|m| m.kind == *kind))
        .map(|kind| {
            let ready = models.iter().filter(|m| m.kind == kind && usable(m));
            (kind, ready.count())
        })
        .collect()
}

impl Desktop {
    /// Whether the Models tab shows the models on this computer.
    pub(super) fn ai_shows_local(&self) -> bool {
        self.nav.ai_router.pick == ModelPick::Local
    }

    /// The choice between all, cloud, local, free and paid models, and the
    /// keys that reach them. Each says how many can be used, except the
    /// local ones, which are not all the router's.
    pub(super) fn ai_model_pick(&self, cx: &mut Context<Self>) -> AnyElement {
        let kind = self.nav.ai_router.kind;
        let look = self.ai_look();
        let of_kind: Vec<&RouterModel> = look
            .iter()
            .flat_map(|look| &look.models)
            .filter(|m| m.kind == kind)
            .collect();
        let keys = self.desk("ai").tab == "keys";
        let known = self.ai_look().is_some();
        let mut choices: Vec<(Option<ModelPick>, String)> = ModelPick::ALL
            .into_iter()
            .map(|pick| {
                let name = pick.name();
                if !known || pick == ModelPick::Local {
                    return (Some(pick), name);
                }
                let ready = of_kind.iter().filter(|m| usable(m) && pick.takes(m));
                (
                    Some(pick),
                    format!("{name} {}", theme::count(ready.count() as f64)),
                )
            })
            .collect();
        if self.labs_on() || keys {
            choices.push((None, label("stack.ai.tab.keys")));
        }
        let chosen = (!keys).then_some(self.nav.ai_router.pick);
        self.desk_choice(
            "ai-cost",
            choices,
            &chosen,
            |this, pick, window, cx| {
                let Some(pick) = pick else {
                    this.desk_open("ai", "keys", cx);
                    return this.poll_ai_router(window, cx);
                };
                this.nav.ai_router.pick = pick;
                this.desk_open("ai", "models", cx);
                this.desk_restart("ai");
            },
            cx,
        )
    }

    pub(super) fn ai_models_table(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (kind, cost) = (self.nav.ai_router.kind, self.nav.ai_router.pick);
        let missing = self.ai_router_missing();
        let look = self.ai_look();
        let of_kind: Vec<&RouterModel> = look
            .iter()
            .flat_map(|look| &look.models)
            .filter(|m| m.kind == kind)
            .collect();
        let models: Vec<&RouterModel> = of_kind.iter().copied().filter(|m| cost.takes(m)).collect();
        let changing = self.ai_router_changing();
        let by_cost = self.ai_model_pick(cx);
        if cost == ModelPick::Local {
            return self.ai_local_table(by_cost, window, cx);
        }
        let mut above = Vec::new();
        if let Some(look) = look {
            let kinds = kinds(&look.models)
                .into_iter()
                .map(|(kind, ready)| {
                    let name = kind_name(kind);
                    (kind, format!("{name} {}", theme::count(ready as f64)))
                })
                .collect();
            let choice = self.desk_choice(
                "ai-kind",
                kinds,
                &kind,
                |this, kind, _, _| {
                    this.nav.ai_router.kind = kind;
                    this.desk_restart("ai");
                },
                cx,
            );
            let pick = (kind == ModelKind::Chat).then(|| self.ai_strategy(&look.strategy, cx));
            above.push(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x(px(20.))
                    .gap_y(px(8.))
                    .child(by_cost)
                    .child(choice)
                    .children(pick)
                    .into_any_element(),
            );
        } else {
            // The local models can be reached while the router is off.
            above.push(by_cost);
        }
        let mut row = |model: &RouterModel, cx: &mut Context<Self>| {
            self.ai_routed_row(model, changing, window, cx)
        };
        let ready: Vec<DeskRow> = models
            .iter()
            .filter(|m| usable(m) && !m.volunteers())
            .map(|m| row(m, cx))
            .collect();
        // There are many, and they come first in the router's order.
        let volunteers: Vec<DeskRow> = models
            .iter()
            .filter(|m| usable(m) && m.volunteers())
            .map(|m| row(m, cx))
            .collect();
        let others: Vec<DeskRow> = models
            .iter()
            .filter(|m| !usable(m))
            .map(|m| row(m, cx))
            .collect();
        let mut groups = vec![DeskGroup {
            title: label("stack.ai.routed.ready"),
            rows: ready,
            controls: Vec::new(),
            empty: if look.is_some() && cost != ModelPick::All {
                label("stack.ai.routed.cost.none")
            } else if look.is_some() {
                label("stack.ai.routed.noneReady")
            } else {
                missing
            },
        }];
        if !volunteers.is_empty() {
            groups.push(DeskGroup {
                title: label("stack.ai.routed.volunteers"),
                rows: volunteers,
                controls: Vec::new(),
                empty: String::new(),
            });
        }
        if !others.is_empty() {
            groups.push(DeskGroup {
                title: label("stack.ai.routed.noKey"),
                rows: others,
                controls: Vec::new(),
                empty: String::new(),
            });
        }
        let selected = self.desk("ai").selected.clone().unwrap_or_default();
        let pane = models
            .iter()
            .find(|m| model_key(m) == selected)
            .map(|m| self.ai_routed_pane(m, changing, cx));
        let column = |name: String, width, figures, least| DeskColumn {
            name,
            width,
            figures,
            least,
        };
        let columns = vec![
            column(label("stack.ai.routed.provider"), Some(170.), false, 560.),
            column(label("stack.ai.routed.context"), Some(90.), true, 760.),
            column(label("stack.ai.routed.cost.name"), Some(130.), false, 680.),
            column(label("stack.ai.routed.free"), Some(170.), false, 900.),
            column(label("stack.ai.routed.use"), Some(110.), true, 0.),
        ];
        self.desk_table("ai", above, columns, groups, pane, window, cx)
    }

    /// How the router picks a chat model. One set on its web page that is
    /// not offered here shows as none of them.
    fn ai_strategy(&self, strategy: &str, cx: &mut Context<Self>) -> AnyElement {
        let choices = STRATEGIES
            .into_iter()
            .map(|id| (id, label(&format!("stack.ai.routed.strategy.{id}"))))
            .collect();
        let chosen = STRATEGIES
            .into_iter()
            .find(|id| *id == strategy)
            .unwrap_or_default();
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .text_color(self.nav.palette.muted)
                    .child(label("stack.ai.routed.pick")),
            )
            .child(self.desk_choice(
                "ai-strategy",
                choices,
                &chosen,
                |this, id, window, cx| {
                    let name = id.to_owned();
                    this.ai_router_do(RouterChange::Strategy { name }, window, cx);
                },
                cx,
            ))
            .into_any_element()
    }

    fn ai_routed_icon(&self, model: &RouterModel) -> AnyElement {
        // A model of no known family shows who offers it.
        let logo = model_names::family_logo(&model.model)
            .or_else(|| model_names::family_logo(&model.name))
            .or_else(|| logos::for_ai(&self.ai_provider_name(&model.provider)));
        let other = match model.kind {
            ModelKind::Search => "SearchIcon",
            _ => "ChipIcon",
        };
        self.stack_logo(logo, other)
    }

    fn ai_routed_row(
        &self,
        model: &RouterModel,
        changing: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> DeskRow {
        let provider = self.ai_provider_name(&model.provider);
        let (kind, id) = (model.kind, model.id);
        let last = if model.retired {
            DeskCell::state(label("stack.ai.routed.retired"), "warn")
        } else if model.keys == 0 {
            let provider = model.provider.clone();
            let add = self
                .btn_small(
                    SharedString::from(format!("ai-routed-key-{}-{id}", kind.id())),
                    label("stack.ai.keys.add"),
                    Some("KeyIcon"),
                    Tone::Plain,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ai_open_provider(&provider, window, cx)
                }));
            DeskCell::buttons(add.into_any_element())
        } else {
            DeskCell::buttons(self.toggle(
                format!("ai-routed-{}-{id}", kind.id()),
                model.name.clone(),
                model.enabled,
                changing,
                move |this, on, window, cx| {
                    this.ai_router_do(RouterChange::Model { kind, id, on }, window, cx)
                },
                window,
                cx,
            ))
        };
        DeskRow {
            nested: false,
            key: model_key(model),
            icon: self.ai_routed_icon(model),
            name: model.name.clone(),
            terms: vec![model.model.clone(), provider.clone()],
            cells: vec![
                DeskCell::text(provider),
                model.context.map_or_else(DeskCell::none, |tokens| {
                    DeskCell::counted(super::ai_activity::short_count(tokens), tokens as f64)
                }),
                DeskCell::text(cost_name(model)),
                DeskCell::text(model.quota.clone()),
                last,
            ],
            button: None,
        }
    }

    fn ai_routed_pane(
        &self,
        model: &RouterModel,
        changing: bool,
        cx: &mut Context<Self>,
    ) -> DeskPane {
        let provider = self.ai_provider_name(&model.provider);
        let count = |value: u64| theme::count(value as f64);
        let mut facts = vec![
            (label("stack.ai.routed.provider"), provider),
            (label("stack.ai.routed.cost.name"), cost_name(model)),
        ];
        for (name, value) in [
            ("context", model.context),
            ("dimensions", model.dimensions),
            ("perMinute", model.requests_per_minute),
            ("perDay", model.requests_per_day),
            ("tokensMinute", model.tokens_per_minute),
            ("tokensDay", model.tokens_per_day),
        ] {
            let name = label(&format!("stack.ai.routed.{name}"));
            facts.extend(value.map(|value| (name, count(value))));
        }
        if !model.quota.is_empty() {
            facts.push((label("stack.ai.routed.free"), model.quota.clone()));
        }
        let abilities: Vec<String> = [
            (model.vision, "stack.ai.routed.vision"),
            (model.tools, "stack.ai.routed.tools"),
        ]
        .into_iter()
        .filter(|(can, _)| *can)
        .map(|(_, name)| label(name))
        .collect();
        if !abilities.is_empty() {
            facts.push((label("stack.ai.routed.abilities"), abilities.join(", ")));
        }
        let mut buttons = Vec::new();
        let mut notes = Vec::new();
        if model.cost().paid {
            notes.push(self.ai_pane_note(label("stack.ai.routed.cost.note")));
        }
        if model.volunteers() {
            notes.push(self.ai_pane_note(label("stack.ai.routed.volunteersNote")));
        }
        let chat = model.kind == ModelKind::Chat;
        if chat {
            facts.push((label("stack.ai.routed.order"), count(model.order.into())));
        }
        if usable(model) && chat {
            let name = model.model.clone();
            buttons.push(
                self.btn_small(
                    "ai-routed-chat",
                    label("stack.ai.routed.chatWith"),
                    Some("ChatIcon"),
                    Tone::Accent,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.nav.ai_router.model = name.clone();
                    this.desk_open("ai", "chat", cx);
                    this.poll_page(window, cx);
                    cx.notify();
                }))
                .into_any_element(),
            );
            let id = model.id;
            buttons.push(
                self.btn_small(
                    "ai-routed-first",
                    label("stack.ai.routed.first"),
                    Some("ChevronUp"),
                    Tone::Plain,
                )
                .inert_dimmed(changing || model.order == 1)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.ai_router_do(RouterChange::First { id }, window, cx)
                }))
                .into_any_element(),
            );
            notes.push(self.ai_pane_note(label("stack.ai.routed.firstNote")));
        }
        let name = model.model.clone();
        buttons.push(
            self.btn_small(
                "ai-routed-copy",
                label("stack.ai.routed.copyName"),
                Some("CopyIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.copy_text(name.clone(), label("stack.ai.routed.modelName"), cx);
                cx.notify();
            }))
            .into_any_element(),
        );
        let mut more = vec![self.desk_buttons(buttons)];
        more.extend(notes);
        DeskPane {
            icon: self.ai_routed_icon(model),
            name: model.name.clone(),
            about: model.model.clone(),
            facts,
            more,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ModelPick, kinds, usable};
    use crate::dev_page::{ModelKind, RouterModel};

    #[test]
    fn only_the_kinds_there_are_can_be_picked() {
        let model = |kind, keys, retired| RouterModel {
            kind,
            keys,
            retired,
            ..RouterModel::default()
        };
        let models = [
            model(ModelKind::Search, 0, false),
            model(ModelKind::Chat, 1, false),
            model(ModelKind::Chat, 2, true),
        ];
        assert!(usable(&models[1]) && !usable(&models[2]));
        let found = kinds(&models);
        assert_eq!(found, [(ModelKind::Chat, 1), (ModelKind::Search, 0)]);
    }

    #[test]
    fn a_model_on_this_computer_is_local_and_free_and_no_other_is_local() {
        let model = |provider: &str, address: &str| RouterModel {
            provider: provider.into(),
            address: address.into(),
            ..RouterModel::default()
        };
        let picks = |m: RouterModel| ModelPick::ALL.map(|pick| pick.takes(&m));
        // All, cloud, local, free, paid.
        let here = model("custom", "http://127.0.0.1:31417/v1");
        assert_eq!(picks(here), [true, false, true, true, false]);
        let own = model("custom", "https://ai.contoso.example/v1");
        assert_eq!(picks(own), [true, true, false, false, true]);
        assert_eq!(picks(model("groq", "")), [true, true, false, true, true]);
    }
}
