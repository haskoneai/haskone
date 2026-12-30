//! The Models tab's Local choice: the models on this computer, which
//! llama.cpp runs, each to load into memory, free, chat with or remove; the
//! ones suggested for this computer and those found on Hugging Face, each
//! with where it would run here and a Download button; and the other apps
//! that run models (Ollama, LM Studio, Jan …), open or
//! not, with the models they keep (`haskone_core::local_runners`). The host
//! does the work (`commands::dev_ai_models`, `commands::dev_ai`).

use super::desk::{DeskCell, DeskColumn, DeskGroup, DeskPane, DeskRow};
use super::*;
use crate::app_command::{AppCommand, PendingCommand, RequestMeta};
use crate::commands::{DevStackTarget, DevStackView, DevVersionAction};
use crate::dev_page::{
    DevAiRunner, DevGateway, DevKeptModel, DevLocalModel, DevModelChange, DevPull,
};
use crate::frontend::logos;
use crate::frontend::widgets::{self, ButtonExt, ToastKind, Tone};
use gpui_kit::component::input::InputEvent;
use haskone_core::llamacpp;
use haskone_core::model_library::{self, Fit, Use};
use haskone_core::model_names;

/// The box that searches Hugging Face, or takes a model's name.
const MODEL_BOX: &str = "aiModelSearch";

/// How llama.cpp stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Engine {
    /// The first look is not finished.
    Looking,
    /// It answers: models can be downloaded and loaded.
    Ready,
    /// Installed, but the local server does not run it now.
    Stopped,
    Paused,
    Installing,
    Missing,
}

fn engine_of(view: Option<&DevStackView>) -> Engine {
    let Some(view) = view else {
        return Engine::Looking;
    };
    let service = view.services.iter().find(|s| s.id == llamacpp::ID);
    let installed = service.is_some_and(|s| {
        s.versions
            .iter()
            .any(|v| matches!(v.state.as_str(), "inUse" | "installed"))
    });
    let installing = service
        .and_then(|s| s.installing.as_ref())
        .is_some_and(|i| i.error.is_none());
    if view.ai.iter().flatten().any(|g| g.id == llamacpp::ID) {
        Engine::Ready
    } else if installing {
        Engine::Installing
    } else if !installed {
        Engine::Missing
    } else if view.ai_paused {
        Engine::Paused
    } else if view.ai.is_none() && view.ai_running {
        Engine::Looking
    } else {
        Engine::Stopped
    }
}

fn percent_of(pull: &DevPull) -> u64 {
    pull.total
        .filter(|total| *total > 0)
        .map_or(0, |total| (pull.done.saturating_mul(100) / total).min(100))
}

fn use_text(good_for: Use) -> String {
    label(match good_for {
        Use::Chat => "stack.ai.local.forChat",
        Use::Code => "stack.ai.local.forCode",
        Use::Vision => "stack.ai.local.forImages",
    })
}

/// A model that can be downloaded.
struct Offer {
    key: String,
    name: String,
    size: u64,
    /// The size is worked out from its parameters, not read.
    about: bool,
    /// What it is good for, or how often it was downloaded.
    note: String,
}

impl Desktop {
    /// The box, made when the tab first shows; Enter searches.
    fn ai_model_box(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.overlay.forms.contains_key(MODEL_BOX) {
            return;
        }
        self.form(MODEL_BOX, "", window, cx);
        let Some(input) = self.overlay.forms.get(MODEL_BOX).cloned() else {
            return;
        };
        cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.ai_model_search(window, cx);
            }
        })
        .detach();
    }

    /// Downloads the model when a whole name was typed (`user/repo:QUANT`),
    /// else searches; an empty box clears the results.
    fn ai_model_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(input) = self.overlay.forms.get(MODEL_BOX).cloned() else {
            return;
        };
        let typed = input.read(cx).value().trim().to_owned();
        let whole = llamacpp::model_name(&typed).filter(|name| name.contains(':'));
        if let Some(name) = whole
            && engine_of(self.held.dev_stack.get()) == Engine::Ready
        {
            self.ai_model_do(name, DevModelChange::Download, window, cx);
            return;
        }
        self.request(
            AppCommand::DevAiModelSearch { query: typed },
            None,
            RequestMeta::default(),
            window,
            cx,
        );
        cx.notify();
    }

    fn ai_model_do(
        &mut self,
        name: String,
        change: DevModelChange,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.request(
            AppCommand::DevAiModel { name, change },
            None,
            RequestMeta::default(),
            window,
            cx,
        );
        cx.notify();
    }

    /// Video memory of the card with the most, and system memory.
    fn ai_memory(&self) -> (u64, u64, u64) {
        self.snapshot.as_ref().map_or((0, 0, 0), |s| {
            let card = s
                .hardware
                .gpus
                .iter()
                .max_by_key(|gpu| gpu.info.dedicated_total);
            (
                card.map_or(0, |gpu| gpu.info.dedicated_total),
                card.map_or(0, |gpu| gpu.dedicated_used),
                s.system.mem_total,
            )
        })
    }

    /// Where a model of `size` bytes runs on this computer.
    fn ai_fit(&self, size: u64) -> DeskCell {
        let (graphics, _, memory) = self.ai_memory();
        match model_library::fit(size, graphics, memory) {
            Some(Fit::Graphics) => DeskCell::state(label("stack.ai.local.onGraphics"), "ok"),
            Some(Fit::Memory) => DeskCell::state(label("stack.ai.local.onProcessor"), "off"),
            Some(Fit::TooLarge) => DeskCell::state(label("stack.ai.local.tooLarge"), "warn"),
            None => DeskCell::none(),
        }
    }

    fn ai_fit_text(&self, size: u64) -> Option<String> {
        let (graphics, _, memory) = self.ai_memory();
        Some(match model_library::fit(size, graphics, memory)? {
            Fit::Graphics => label("stack.ai.local.onGraphicsNote"),
            Fit::Memory => label("stack.ai.local.onProcessorNote"),
            Fit::TooLarge => label("stack.ai.local.tooLargeNote"),
        })
    }

    pub(super) fn ai_local_table(
        &mut self,
        pick: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.ai_model_box(window, cx);
        let view = self.held.dev_stack.get().cloned();
        let engine = engine_of(view.as_ref());
        let gateways: Vec<DevGateway> = view
            .iter()
            .flat_map(|v| v.ai.iter().flatten())
            .cloned()
            .collect();
        let models: Vec<DevLocalModel> = gateways
            .iter()
            .find(|g| g.id == llamacpp::ID)
            .map(|g| g.local_models.clone())
            .unwrap_or_default();
        let runners: Vec<DevAiRunner> = view
            .as_ref()
            .map(|v| v.ai_runners.clone())
            .unwrap_or_default();
        let pull = view.as_ref().and_then(|v| v.ai_pull.clone());

        let mut above = vec![pick, self.ai_local_status(engine, view.as_ref())];
        above.extend(self.desk_tiles("ai", self.ai_local_tiles(&models, &runners), window));
        if let Some((name, error)) = pull
            .as_ref()
            .and_then(|p| Some((p.name.clone(), p.error.clone()?)))
        {
            let name = model_names::friendly(&name).title;
            above.push(self.desk_note(
                tr!("stack.ai.modelFailed", name = name, error = error),
                true,
            ));
        }
        let install_error = view
            .iter()
            .flat_map(|v| &v.services)
            .find(|s| s.id == llamacpp::ID)
            .and_then(|s| s.installing.as_ref()?.error.clone());
        above.extend(install_error.map(|error| self.desk_note(error, true)));
        above.push(self.ai_model_bar(window, cx));

        let running = pull.as_ref().filter(|p| !p.finished);
        let mut groups = Vec::new();
        let search = view.as_ref().and_then(|v| v.ai_search.clone());
        let mut offers: Vec<Offer> = Vec::new();
        if let Some(search) = &search {
            let found: Vec<Offer> = search
                .models
                .iter()
                .map(|m| Offer {
                    key: format!("found:{}", m.name),
                    name: m.name.clone(),
                    size: m.size,
                    about: true,
                    note: tr!(
                        "stack.ai.local.downloads",
                        value = super::ai_activity::short_count(m.downloads)
                    ),
                })
                .collect();
            let clear = self
                .btn_small(
                    "ai-search-clear",
                    label("stack.ai.local.clear"),
                    Some("CloseIcon"),
                    Tone::Ghost,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.overlay.forms.remove(MODEL_BOX);
                    this.request(
                        AppCommand::DevAiModelSearch {
                            query: String::new(),
                        },
                        None,
                        RequestMeta::default(),
                        window,
                        cx,
                    );
                    cx.notify();
                }))
                .into_any_element();
            groups.push(DeskGroup {
                title: label("stack.ai.local.found"),
                rows: self.ai_offer_rows(&found, &models, running, engine, cx),
                controls: vec![clear],
                empty: if search.running {
                    label("stack.ai.local.searching")
                } else if search.failed {
                    label("stack.ai.local.searchFailed")
                } else {
                    tr!("stack.ai.local.noneFound", query = search.query.clone())
                },
            });
            offers.extend(found);
        }
        groups.push(DeskGroup {
            title: label("stack.ai.local.here"),
            rows: self.ai_model_rows(&models, running, cx),
            controls: Vec::new(),
            empty: match engine {
                Engine::Looking => label("stack.ai.looking"),
                Engine::Ready => label("stack.ai.noLocalModels"),
                Engine::Missing | Engine::Installing => label("stack.ai.engineMissing"),
                Engine::Stopped | Engine::Paused => tr!(
                    "stack.ai.local.startToSee",
                    router = haskone_core::catalog::ai_router_name()
                ),
            },
        });
        let kept: Vec<DeskRow> = runners
            .iter()
            .flat_map(|r| r.models.iter().map(|m| self.ai_kept_row(r, m)))
            .collect();
        if !kept.is_empty() {
            groups.push(DeskGroup {
                title: label("stack.ai.local.elsewhere"),
                rows: kept,
                controls: Vec::new(),
                empty: String::new(),
            });
        }
        let picks: Vec<Offer> = model_library::PICKS
            .iter()
            .filter(|pick| {
                !models
                    .iter()
                    .any(|m| model_library::same(&m.name, pick.name))
            })
            .map(|pick| Offer {
                key: format!("pick:{}", pick.name),
                name: pick.name.to_owned(),
                size: pick.size,
                about: false,
                note: use_text(pick.good_for),
            })
            .collect();
        groups.push(DeskGroup {
            title: label("stack.ai.local.suggested"),
            rows: self.ai_offer_rows(&picks, &models, running, engine, cx),
            controls: Vec::new(),
            empty: String::new(),
        });
        offers.extend(picks);
        let others: Vec<DevGateway> = gateways
            .into_iter()
            .filter(|g| !g.router && g.id != llamacpp::ID)
            .collect();
        // Installed, but not answering on a port.
        let closed: Vec<DevAiRunner> = runners
            .iter()
            .filter(|r| r.installed && !others.iter().any(|g| g.id == r.id))
            .cloned()
            .collect();
        if !others.is_empty() || !closed.is_empty() {
            let mut rows: Vec<DeskRow> = others.iter().map(|g| self.ai_runner_row(g)).collect();
            rows.extend(closed.iter().map(|r| self.ai_closed_row(r, cx)));
            groups.push(DeskGroup {
                title: label("stack.ai.local.runners"),
                rows,
                controls: Vec::new(),
                empty: String::new(),
            });
        }

        let selected = self.desk("ai").selected.clone().unwrap_or_default();
        let pane = if let Some(model) = models.iter().find(|m| model_key(m) == selected) {
            Some(self.ai_model_pane(model, cx))
        } else if let Some(offer) = offers.iter().find(|o| o.key == selected) {
            Some(self.ai_offer_pane(offer, running, engine, cx))
        } else if let Some(gateway) = others.iter().find(|g| runner_key(&g.id) == selected) {
            Some(self.ai_runner_pane(gateway, cx))
        } else if let Some(runner) = closed.iter().find(|r| runner_key(&r.id) == selected) {
            Some(self.ai_closed_pane(runner, cx))
        } else {
            runners
                .iter()
                .flat_map(|r| r.models.iter().map(move |m| (r, m)))
                .find(|(r, m)| kept_key(r, m) == selected)
                .map(|(r, m)| self.ai_kept_pane(r, m, cx))
        };
        let column = |name: String, width, figures, least| DeskColumn {
            name,
            width,
            figures,
            least,
        };
        let columns = vec![
            column(label("performance.disk.page.details"), None, false, 820.),
            column(label("stack.ai.local.size"), Some(90.), true, 560.),
            column(label("stack.runsOn"), Some(170.), false, 700.),
            column(label("common.status"), Some(150.), false, 480.),
            column(String::new(), Some(130.), true, 0.),
        ];
        self.desk_table("ai", above, columns, groups, pane, window, cx)
    }

    fn ai_local_status(&self, engine: Engine, view: Option<&DevStackView>) -> AnyElement {
        let address = view
            .into_iter()
            .flat_map(|v| v.ai.iter().flatten())
            .find(|g| g.id == llamacpp::ID)
            .map(|g| format!("llama.cpp · {}", g.api))
            .unwrap_or_default();
        let (text, tone, note) = match engine {
            Engine::Ready => ("stack.ai.local.ready", "ok", address),
            Engine::Looking => ("stack.checking", "busy", String::new()),
            Engine::Installing => ("stack.versions.installingThis", "busy", "llama.cpp".into()),
            Engine::Missing => (
                "stack.ai.local.missing",
                "off",
                label("stack.ai.engineMissing"),
            ),
            Engine::Paused => ("stack.ai.tab.statusPaused", "off", String::new()),
            Engine::Stopped => (
                "stack.ai.local.stopped",
                "off",
                tr!(
                    "stack.ai.withRouter",
                    router = haskone_core::catalog::ai_router_name()
                ),
            ),
        };
        self.desk_status(label(text), tone, note)
    }

    /// Chat while a model can answer, or Install without llama.cpp: the
    /// page's buttons on this tab.
    pub(super) fn ai_local_actions(
        &self,
        view: &DevStackView,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        match engine_of(Some(view)) {
            Engine::Ready => self
                .ai_chat_button("ai-local-chat", cx)
                .into_iter()
                .collect(),
            Engine::Missing => {
                let service = view.services.iter().find(|s| s.id == llamacpp::ID);
                self.ai_install_button("ai-local-install", service, view.cli_found, cx)
                    .into_iter()
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    /// llama.cpp's own chat page, once there is a model to talk to.
    fn ai_chat_button(&self, id: &'static str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let gateway = self
            .held
            .dev_stack
            .get()
            .and_then(|v| v.ai.iter().flatten().find(|g| g.id == llamacpp::ID))
            .filter(|g| !g.local_models.is_empty())?;
        let page = gateway.dashboard.clone()?;
        Some(
            self.btn(
                id,
                label("stack.ai.local.chat"),
                Some("ChatIcon"),
                Tone::Accent,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.stack_open(DevStackTarget::Address(page.clone()), window, cx)
            }))
            .into_any_element(),
        )
    }

    /// Installs a catalog server's newest version, as the Software tab does.
    pub(super) fn ai_install_button(
        &self,
        id: &'static str,
        service: Option<&crate::commands::DevService>,
        cli_found: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let service = service?;
        let version = service
            .versions
            .iter()
            .find(|v| v.state == "available")?
            .name
            .clone();
        let busy = !cli_found
            || service
                .installing
                .as_ref()
                .is_some_and(|i| i.error.is_none());
        let catalog = service.id.clone();
        Some(
            self.btn(
                id,
                label("stack.versions.install"),
                Some("DownloadIcon"),
                if busy { Tone::Plain } else { Tone::Accent },
            )
            .inert_dimmed(busy)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.stack_version_do(
                    DevVersionAction::Install,
                    catalog.clone(),
                    version.clone(),
                    window,
                    cx,
                )
            }))
            .into_any_element(),
        )
    }

    fn ai_local_tiles(&self, models: &[DevLocalModel], runners: &[DevAiRunner]) -> Vec<AnyElement> {
        let p = self.nav.palette;
        // Those of other apps count too: they take the same disk.
        let sizes: Vec<u64> = models
            .iter()
            .map(|m| m.size)
            .chain(runners.iter().flat_map(|r| &r.models).map(|m| m.size))
            .collect();
        let missing = label("format.missing");
        let loaded: Vec<String> = models
            .iter()
            .filter(|m| m.loaded)
            .map(|m| model_names::friendly(&m.name).title)
            .collect();
        let engine = haskone_core::ai_programs::server(llamacpp::PROGRAM).and_then(|known| {
            let programs = &self.nav.ai_load.programs;
            programs.iter().find(|p| p.known.id == known.id)
        });
        let (graphics, used, _) = self.ai_memory();
        let requests = self
            .held
            .ai_activity
            .get()
            .and_then(|a| a.usage.as_ref())
            .map(|usage| {
                usage
                    .iter()
                    .filter(|u| models.iter().any(|m| m.name == u.model))
                    .map(|u| u.requests)
                    .sum::<u64>()
            });
        [
            self.dash_tile(
                label("stack.ai.local.models"),
                theme::count(sizes.len() as f64),
                theme::bytes(sizes.iter().sum::<u64>() as f64, false),
                None,
            ),
            self.dash_tile(
                label("stack.ai.modelLoaded"),
                theme::count(loaded.len() as f64),
                loaded.join(", "),
                None,
            ),
            self.dash_tile(
                label("common.resource.memory"),
                engine.map_or_else(|| missing.clone(), |e| theme::bytes(e.memory as f64, false)),
                "llama.cpp".to_owned(),
                None,
            ),
            self.dash_tile(
                label("details.gpuDedicated"),
                if graphics > 0 {
                    theme::bytes(used as f64, false)
                } else {
                    missing.clone()
                },
                if graphics > 0 {
                    tr!(
                        "stack.ai.local.ofTotal",
                        value = theme::bytes(graphics as f64, false)
                    )
                } else {
                    String::new()
                },
                (graphics > 0).then(|| {
                    // How full the card is.
                    div()
                        .h_full()
                        .flex()
                        .items_center()
                        .child(
                            div().w_full().h(px(6.)).rounded_full().bg(p.stroke).child(
                                div()
                                    .h_full()
                                    .rounded_full()
                                    .bg(p.gpu)
                                    .w(relative((used as f32 / graphics as f32).min(1.))),
                            ),
                        )
                        .into_any_element()
                }),
            ),
            self.dash_tile(
                label("stack.ai.tab.requests"),
                requests.map_or(missing, |count| theme::count(count as f64)),
                label("stack.ai.tab.sevenDays"),
                None,
            ),
        ]
        .into_iter()
        .map(IntoElement::into_any_element)
        .collect()
    }

    /// The box over the table: search Hugging Face, or type a whole name.
    fn ai_model_bar(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let field = self.overlay.forms.get(MODEL_BOX).map(|input| {
            self.text_field(
                input,
                widgets::input(input),
                label("stack.ai.local.searchHint").into(),
                true,
                window,
                cx,
            )
        });
        let search = self
            .btn(
                "ai-model-search",
                label("stack.ai.local.search"),
                Some("SearchIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(|this, _, window, cx| this.ai_model_search(window, cx)));
        let browse = self
            .btn(
                "ai-models-browse",
                label("stack.ai.browseModels"),
                Some("ExternalIcon"),
                Tone::Ghost,
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.stack_open(
                    DevStackTarget::Address(llamacpp::LIBRARY.into()),
                    window,
                    cx,
                )
            }));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .min_w(px(220.))
                    .max_w(px(460.))
                    .children(field),
            )
            .child(search)
            .child(browse)
            .into_any_element()
    }

    fn ai_changing(&self) -> bool {
        self.pending
            .values()
            .any(|p| matches!(p.command, PendingCommand::Unit("dev_ai_model")))
    }

    fn ai_change_button(
        &self,
        id: String,
        name: &str,
        change: DevModelChange,
        ready: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (text, glyph) = match change {
            DevModelChange::Download => ("stack.ai.modelDownload", "DownloadIcon"),
            DevModelChange::Cancel => ("common.cancel", "CloseIcon"),
            DevModelChange::Load => ("stack.ai.local.load", "PlayIcon"),
            DevModelChange::Unload => ("stack.ai.local.unload", "PowerIcon"),
            DevModelChange::Remove => ("stack.versions.remove", "TrashIcon"),
        };
        let name = name.to_owned();
        // A model needs llama.cpp to run it: the button says so instead of only being off.
        let missing = change == DevModelChange::Download
            && engine_of(self.held.dev_stack.get()) == Engine::Missing;
        self.btn_small(
            SharedString::from(id),
            label(text),
            Some(glyph),
            Tone::Plain,
        )
        .inert_dimmed(!ready || self.ai_changing())
        .when(missing, |b| {
            b.tooltip(|window, cx| {
                widgets::wrapping_tooltip(
                    label("stack.ai.engineMissing").into(),
                    px(240.),
                    window,
                    cx,
                )
            })
        })
        .on_click(cx.listener(move |this, _, window, cx| {
            this.ai_model_do(name.clone(), change, window, cx)
        }))
        .into_any_element()
    }

    /// The models on this computer, with the one being downloaded first.
    fn ai_model_rows(
        &self,
        models: &[DevLocalModel],
        running: Option<&DevPull>,
        cx: &mut Context<Self>,
    ) -> Vec<DeskRow> {
        let mut rows = Vec::new();
        if let Some(pull) = running {
            let friendly = model_names::friendly(&pull.name);
            rows.push(DeskRow {
                nested: false,
                key: format!("pull:{}", pull.name),
                icon: self.stack_logo(friendly.logo, "ChipIcon"),
                name: friendly.title,
                cells: vec![
                    DeskCell::text(friendly.publisher.unwrap_or_default()),
                    pull.total.map_or_else(DeskCell::none, |total| {
                        DeskCell::counted(theme::bytes(total as f64, false), total as f64)
                    }),
                    pull.total
                        .map_or_else(DeskCell::none, |total| self.ai_fit(total)),
                    DeskCell::state(
                        tr!("stack.ai.local.downloading", percent = percent_of(pull)),
                        "busy",
                    ),
                    DeskCell::buttons(self.ai_change_button(
                        "ai-model-cancel".into(),
                        &pull.name,
                        DevModelChange::Cancel,
                        true,
                        cx,
                    )),
                ],
                terms: vec![pull.name.clone()],
                button: None,
            });
        }
        for (index, model) in models.iter().enumerate() {
            let friendly = model_names::friendly(&model.name);
            let (state, tone) = model_state(model);
            let change = if model.loaded {
                DevModelChange::Unload
            } else {
                DevModelChange::Load
            };
            rows.push(DeskRow {
                nested: false,
                key: model_key(model),
                icon: self.stack_logo(friendly.logo, "ChipIcon"),
                name: friendly.title.clone(),
                cells: vec![
                    DeskCell::text(model_facts(&model.name, model.own)),
                    DeskCell::counted(theme::bytes(model.size as f64, false), model.size as f64),
                    self.ai_fit(model.size),
                    DeskCell::state(state, tone),
                    DeskCell::buttons(self.ai_change_button(
                        format!("ai-model-load-{index}"),
                        &model.name,
                        change,
                        !model.loading,
                        cx,
                    )),
                ],
                terms: vec![
                    model.name.clone(),
                    friendly.maker.unwrap_or_default().to_owned(),
                ],
                button: None,
            });
        }
        rows
    }

    fn ai_offer_rows(
        &self,
        offers: &[Offer],
        models: &[DevLocalModel],
        running: Option<&DevPull>,
        engine: Engine,
        cx: &mut Context<Self>,
    ) -> Vec<DeskRow> {
        offers
            .iter()
            .map(|offer| {
                let friendly = model_names::friendly(&offer.name);
                let mut facts: Vec<String> = vec![offer.note.clone()];
                facts.extend(friendly.maker.map(str::to_owned));
                facts.extend(friendly.publisher.clone());
                // A maker that publishes its own files is named once.
                facts.dedup();
                let facts = facts.join(" · ");
                let here = models
                    .iter()
                    .any(|m| model_library::same(&m.name, &offer.name));
                DeskRow {
                    nested: false,
                    key: offer.key.clone(),
                    icon: self.stack_logo(friendly.logo, "ChipIcon"),
                    name: friendly.title,
                    terms: vec![offer.name.clone(), facts.clone()],
                    cells: vec![
                        DeskCell::text(facts),
                        if offer.size == 0 {
                            DeskCell::none()
                        } else {
                            DeskCell::counted(offer_size(offer), offer.size as f64)
                        },
                        self.ai_fit(offer.size),
                        if here {
                            DeskCell::state(label("stack.ai.toolInstalled"), "ok")
                        } else {
                            DeskCell::none()
                        },
                        if here {
                            DeskCell::none()
                        } else {
                            DeskCell::buttons(self.ai_change_button(
                                format!("ai-model-get-{}", offer.key),
                                &offer.name,
                                DevModelChange::Download,
                                engine == Engine::Ready && running.is_none(),
                                cx,
                            ))
                        },
                    ],
                    button: None,
                }
            })
            .collect()
    }

    fn ai_model_pane(&self, model: &DevLocalModel, cx: &mut Context<Self>) -> DeskPane {
        let friendly = model_names::friendly(&model.name);
        let mut facts = name_facts(&friendly);
        facts.push((
            label("stack.ai.local.size"),
            theme::bytes(model.size as f64, false),
        ));
        facts.push((label("common.status"), model_state(model).0));
        let change = if model.loaded {
            DevModelChange::Unload
        } else {
            DevModelChange::Load
        };
        let mut buttons = vec![self.ai_change_button(
            "ai-pane-load".into(),
            &model.name,
            change,
            !model.loading,
            cx,
        )];
        buttons.push(self.ai_copy_name(&model.name, cx));
        if !model.own {
            buttons.push(self.ai_hub_button(&model.name, cx));
            let name = model.name.clone();
            let title = friendly.title.clone();
            let size = theme::bytes(model.size as f64, false);
            buttons.push(
                self.btn_small(
                    "ai-pane-remove",
                    label("stack.versions.remove"),
                    Some("TrashIcon"),
                    Tone::Plain,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    let name = name.clone();
                    this.ask(
                        tr!("stack.ai.modelRemove", name = title.clone()),
                        tr!(
                            "stack.ai.modelRemoveAsk",
                            name = title.clone(),
                            size = size.clone()
                        ),
                        label("stack.versions.remove"),
                        true,
                        move |this, window, cx| {
                            this.ai_model_do(name.clone(), DevModelChange::Remove, window, cx)
                        },
                        window,
                        cx,
                    )
                }))
                .into_any_element(),
            );
        }
        let mut more = vec![self.desk_buttons(buttons)];
        more.extend(self.ai_fit_text(model.size).map(|t| self.ai_pane_note(t)));
        if model.own {
            more.push(self.ai_pane_note(label("stack.ai.local.ownNote")));
        }
        DeskPane {
            icon: self.stack_logo(friendly.logo, "ChipIcon"),
            name: friendly.title,
            about: model.name.clone(),
            facts,
            more,
        }
    }

    fn ai_offer_pane(
        &self,
        offer: &Offer,
        running: Option<&DevPull>,
        engine: Engine,
        cx: &mut Context<Self>,
    ) -> DeskPane {
        let friendly = model_names::friendly(&offer.name);
        let mut facts = name_facts(&friendly);
        if offer.size > 0 {
            facts.push((label("stack.ai.local.size"), offer_size(offer)));
        }
        let get = self.ai_change_button(
            "ai-pane-get".into(),
            &offer.name,
            DevModelChange::Download,
            engine == Engine::Ready && running.is_none(),
            cx,
        );
        let mut more = vec![
            self.desk_buttons(vec![get, self.ai_hub_button(&offer.name, cx)]),
            self.ai_pane_note(offer.note.clone()),
        ];
        more.extend(self.ai_fit_text(offer.size).map(|t| self.ai_pane_note(t)));
        if engine != Engine::Ready {
            more.push(self.ai_pane_note(tr!(
                "stack.ai.local.startToSee",
                router = haskone_core::catalog::ai_router_name()
            )));
        }
        DeskPane {
            icon: self.stack_logo(friendly.logo, "ChipIcon"),
            name: friendly.title,
            about: offer.name.clone(),
            facts,
            more,
        }
    }

    /// A model's page on Hugging Face.
    fn ai_hub_button(&self, name: &str, cx: &mut Context<Self>) -> AnyElement {
        let repo = name.split(':').next().unwrap_or_default();
        let page = format!("https://huggingface.co/{repo}");
        self.btn_small(
            "ai-pane-hub",
            "Hugging Face",
            Some("ExternalIcon"),
            Tone::Plain,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.stack_open(DevStackTarget::Address(page.clone()), window, cx)
        }))
        .into_any_element()
    }

    /// Copies the name apps ask for the model by.
    fn ai_copy_name(&self, name: &str, cx: &mut Context<Self>) -> AnyElement {
        let name = name.to_owned();
        self.btn_small(
            "ai-pane-copy",
            label("stack.ai.local.copyName"),
            Some("CopyIcon"),
            Tone::Plain,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            // Fixture input must not overwrite the user's clipboard.
            if this.options.fixture.is_none() {
                cx.write_to_clipboard(ClipboardItem::new_string(name.clone()));
            }
            this.notify_toast_for(
                ToastKind::Success,
                tr!("actions.copied", what = label("common.name")),
                1800,
            );
            cx.notify();
        }))
        .into_any_element()
    }

    fn ai_runner_row(&self, gateway: &DevGateway) -> DeskRow {
        let facts = runner_facts(gateway);
        DeskRow {
            nested: false,
            key: runner_key(&gateway.id),
            icon: self.stack_logo(logos::for_ai(&gateway.name), "ChipIcon"),
            name: gateway.name.clone(),
            terms: vec![facts.clone()],
            cells: vec![
                DeskCell::text(facts),
                DeskCell::none(),
                DeskCell::none(),
                DeskCell::state(label("stack.state.running"), "ok"),
                DeskCell::none(),
            ],
            button: None,
        }
    }

    /// Its program runs, whether or not it answers on a port.
    fn ai_runner_state(&self, runner: &DevAiRunner) -> (String, &'static str) {
        let programs = &self.nav.ai_load.programs;
        if programs.iter().any(|p| p.known.id == runner.id) {
            (label("stack.state.running"), "ok")
        } else {
            (label("stack.ai.toolInstalled"), "off")
        }
    }

    fn ai_open_runner(
        &self,
        id: String,
        runner: &DevAiRunner,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let target = runner.id.clone();
        self.btn_small(
            SharedString::from(id),
            label("stack.open"),
            Some("ExternalIcon"),
            Tone::Plain,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.stack_open(DevStackTarget::Runner(target.clone()), window, cx)
        }))
        .into_any_element()
    }

    fn ai_closed_row(&self, runner: &DevAiRunner, cx: &mut Context<Self>) -> DeskRow {
        let (state, tone) = self.ai_runner_state(runner);
        DeskRow {
            nested: false,
            key: runner_key(&runner.id),
            icon: self.stack_logo(logos::for_ai(&runner.name), "ChipIcon"),
            name: runner.name.clone(),
            terms: Vec::new(),
            cells: vec![
                DeskCell::text(tr!("stack.ai.models", count = runner.models.len())),
                kept_size(runner),
                DeskCell::none(),
                DeskCell::state(state, tone),
                DeskCell::buttons(self.ai_open_runner(
                    format!("ai-runner-start-{}", runner.id),
                    runner,
                    cx,
                )),
            ],
            button: None,
        }
    }

    fn ai_closed_pane(&self, runner: &DevAiRunner, cx: &mut Context<Self>) -> DeskPane {
        DeskPane {
            icon: self.stack_logo(logos::for_ai(&runner.name), "ChipIcon"),
            name: runner.name.clone(),
            about: String::new(),
            facts: vec![
                (label("common.status"), self.ai_runner_state(runner).0),
                (
                    label("stack.ai.local.models"),
                    theme::count(runner.models.len() as f64),
                ),
            ],
            more: vec![
                self.desk_buttons(vec![self.ai_open_runner(
                    "ai-runner-start".into(),
                    runner,
                    cx,
                )]),
                self.ai_pane_note(tr!("stack.ai.local.closedNote", app = runner.name.clone())),
            ],
        }
    }

    /// A model another app keeps.
    fn ai_kept_row(&self, runner: &DevAiRunner, model: &DevKeptModel) -> DeskRow {
        let friendly = model_names::friendly(&model.name);
        let facts = [
            friendly.maker.map(str::to_owned),
            friendly.publisher,
            friendly.quant,
        ];
        DeskRow {
            nested: false,
            key: kept_key(runner, model),
            icon: self.stack_logo(friendly.logo, "ChipIcon"),
            name: friendly.title,
            terms: vec![model.name.clone(), runner.name.clone()],
            cells: vec![
                DeskCell::text(facts.into_iter().flatten().collect::<Vec<_>>().join(" · ")),
                DeskCell::counted(theme::bytes(model.size as f64, false), model.size as f64),
                self.ai_fit(model.size),
                DeskCell::text(runner.name.clone()),
                DeskCell::none(),
            ],
            button: None,
        }
    }

    fn ai_kept_pane(
        &self,
        runner: &DevAiRunner,
        model: &DevKeptModel,
        cx: &mut Context<Self>,
    ) -> DeskPane {
        let friendly = model_names::friendly(&model.name);
        let mut facts = name_facts(&friendly);
        facts.push((
            label("stack.ai.local.size"),
            theme::bytes(model.size as f64, false),
        ));
        facts.push((label("stack.ai.local.keptBy"), runner.name.clone()));
        let mut buttons = Vec::new();
        if runner.installed {
            let target = runner.id.clone();
            buttons.push(
                self.btn_small(
                    "ai-kept-open",
                    tr!("stack.ai.local.openApp", app = runner.name.clone()),
                    Some("ExternalIcon"),
                    Tone::Plain,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.stack_open(DevStackTarget::Runner(target.clone()), window, cx)
                }))
                .into_any_element(),
            );
        }
        buttons.push(self.ai_copy_name(&model.name, cx));
        let mut more = vec![self.desk_buttons(buttons)];
        more.extend(self.ai_fit_text(model.size).map(|t| self.ai_pane_note(t)));
        more.push(self.ai_pane_note(tr!("stack.ai.local.keptNote", app = runner.name.clone())));
        DeskPane {
            icon: self.stack_logo(friendly.logo, "ChipIcon"),
            name: friendly.title,
            about: model.name.clone(),
            facts,
            more,
        }
    }

    fn ai_runner_pane(&self, gateway: &DevGateway, cx: &mut Context<Self>) -> DeskPane {
        let mut facts = Vec::new();
        facts.extend(
            gateway
                .version
                .clone()
                .map(|version| (label("details.version"), version)),
        );
        facts.extend(
            gateway
                .models
                .map(|models| (label("stack.ai.local.models"), theme::count(models as f64))),
        );
        facts.push((label("stack.ai.apiAddress"), gateway.api.clone()));
        let mut buttons = vec![self.ai_copy_address("ai-runner-copy", gateway, cx)];
        buttons.extend(self.ai_dashboard("ai-runner-open", gateway, Tone::Plain, cx));
        DeskPane {
            icon: self.stack_logo(logos::for_ai(&gateway.name), "ChipIcon"),
            name: gateway.name.clone(),
            about: gateway.based_on.clone().unwrap_or_default(),
            facts,
            more: vec![self.desk_buttons(buttons)],
        }
    }
}

fn model_key(model: &DevLocalModel) -> String {
    format!("model:{}", model.name)
}

fn runner_key(id: &str) -> String {
    format!("runner:{id}")
}

fn kept_key(runner: &DevAiRunner, model: &DevKeptModel) -> String {
    format!("kept:{}:{}", runner.id, model.name)
}

fn runner_facts(gateway: &DevGateway) -> String {
    let mut facts: Vec<String> = Vec::new();
    // A copy that was given its own name says what it is.
    facts.extend(gateway.based_on.clone().filter(|p| *p != gateway.name));
    facts.extend(
        gateway
            .models
            .map(|models| tr!("stack.ai.models", count = models)),
    );
    facts.push(gateway.api.clone());
    facts.join(" · ")
}

/// What an app's models take on the disk.
fn kept_size(runner: &DevAiRunner) -> DeskCell {
    let size: u64 = runner.models.iter().map(|m| m.size).sum();
    if size == 0 {
        DeskCell::none()
    } else {
        DeskCell::counted(theme::bytes(size as f64, false), size as f64)
    }
}

fn offer_size(offer: &Offer) -> String {
    let size = theme::bytes(offer.size as f64, false);
    if offer.about {
        tr!("stack.ai.local.aboutSize", value = size)
    } else {
        size
    }
}

fn model_state(model: &DevLocalModel) -> (String, &'static str) {
    if model.loading {
        (label("stack.ai.local.loading"), "busy")
    } else if model.loaded {
        (label("stack.ai.modelLoaded"), "ok")
    } else if model.failed {
        (label("stack.ai.local.loadFailed"), "warn")
    } else {
        (label("stack.ai.local.notLoaded"), "off")
    }
}

/// Maker, publisher and quant, or that it is the user's own file.
fn model_facts(name: &str, own: bool) -> String {
    let friendly = model_names::friendly(name);
    [
        friendly.maker.map(str::to_owned),
        friendly.publisher,
        friendly.quant,
        own.then(|| label("stack.ai.local.own")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
}

fn name_facts(friendly: &model_names::Friendly) -> Vec<(String, String)> {
    [
        ("stack.ai.local.maker", friendly.maker.map(str::to_owned)),
        ("startup.publisher", friendly.publisher.clone()),
        ("stack.ai.local.quant", friendly.quant.clone()),
    ]
    .into_iter()
    .filter_map(|(key, value)| Some((label(key), value?)))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::{Engine, engine_of, percent_of};
    use crate::commands::DevStackView;
    use crate::dev_page::{DevGateway, DevPull, DevService, DevVersion};

    fn stack(state: &str) -> DevStackView {
        DevStackView {
            ai: Some(Vec::new()),
            services: vec![DevService {
                id: "llamacpp".into(),
                versions: vec![DevVersion {
                    name: "b1".into(),
                    state: state.into(),
                }],
                ..DevService::default()
            }],
            ..DevStackView::default()
        }
    }

    #[test]
    fn the_engine_is_missing_stopped_or_ready() {
        assert!(engine_of(None) == Engine::Looking);
        assert!(engine_of(Some(&stack("available"))) == Engine::Missing);
        let mut view = stack("inUse");
        assert!(engine_of(Some(&view)) == Engine::Stopped);
        view.ai_paused = true;
        assert!(engine_of(Some(&view)) == Engine::Paused);
        view.ai = Some(vec![DevGateway {
            id: "llamacpp".into(),
            ..DevGateway::default()
        }]);
        assert!(engine_of(Some(&view)) == Engine::Ready);
    }

    #[test]
    fn progress_stays_between_nothing_and_whole() {
        let pull = |done, total| DevPull {
            done,
            total,
            ..DevPull::default()
        };
        assert_eq!(percent_of(&pull(5, None)), 0);
        assert_eq!(percent_of(&pull(5, Some(0))), 0);
        assert_eq!(percent_of(&pull(1, Some(4))), 25);
        assert_eq!(percent_of(&pull(9, Some(4))), 100);
    }
}
