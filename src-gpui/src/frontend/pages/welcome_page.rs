//! The Welcome page: hask and a greeting for the time of day, a line on how
//! the PC and the local server are doing, what needs attention and quick
//! actions (`welcome_more`), cards that lead to the pages behind them, the
//! weather for a place the user chose (off until then; `crate::weather`),
//! and the builds changed most recently.
use std::time::{Duration, Instant};

use argus_view_logic::welcome::{DayPart, Mood, Sky, uses_fahrenheit};

use super::*;
use crate::app_command::{AppCommand, RequestMeta};
use crate::frontend::widgets::Tone;
use crate::weather::{WeatherState, WeatherView};
use haskone_core::part::Part;

/// The box the place is typed in (`overlay.forms`).
pub(in crate::frontend) const PLACE_BOX: &str = "weatherPlace";
/// The place chosen for the weather; none while the weather is off.
const PLACE: &str = "weatherPlace";
/// How often the page asks the weather again while it shows.
const WEATHER_EVERY: Duration = Duration::from_secs(15 * 60);
const MARK_SIZE: f32 = 88.;
const CONTENT: f32 = 960.;

impl Desktop {
    /// While the page shows: the local server, its diagnosis once each time
    /// the page opens, and the weather now and then.
    pub(in crate::frontend) fn poll_welcome(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.request(
            AppCommand::DevStack { diagnose: false },
            Some(Answer::DevStack),
            RequestMeta::default(),
            window,
            cx,
        );
        let epoch = self.nav.page_epoch;
        if self.nav.welcome_epoch != Some(epoch) {
            self.nav.welcome_epoch = Some(epoch);
            self.stack_diagnose(window, cx);
        }
        self.ask_weather(false, window, cx);
    }

    fn weather_place(&self) -> Option<String> {
        self.prefs
            .get::<Option<String>>(PLACE, None)
            .filter(|place| !place.trim().is_empty())
    }

    /// Asks the weather for the place chosen: when it changed, when the last
    /// answer is old, or at once with `now`.
    fn ask_weather(&mut self, now: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(place) = self.weather_place() else {
            return;
        };
        let fresh = self
            .nav
            .weather_asked
            .as_ref()
            .is_some_and(|(asked, at)| *asked == place && at.elapsed() < WEATHER_EVERY);
        if fresh && !now {
            return;
        }
        self.nav.weather_asked = Some((place.clone(), Instant::now()));
        let fahrenheit = uses_fahrenheit(argus_core::i18n::locale().tag());
        self.request(
            AppCommand::Weather { place, fahrenheit },
            Some(Answer::Weather),
            RequestMeta::default(),
            window,
            cx,
        );
    }

    /// Shows the box for a place, with the place chosen in it.
    fn edit_weather(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let place = self.weather_place().unwrap_or_default();
        self.overlay.forms.remove(PLACE_BOX);
        self.form(PLACE_BOX, &place, window, cx);
        if let Some(input) = self.overlay.forms.get(PLACE_BOX).cloned() {
            cx.subscribe_in(&input, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.choose_place(window, cx);
                }
            })
            .detach();
            Self::focus_search_input(&input, window, cx);
        }
        self.nav.weather_editing = true;
        cx.notify();
    }

    /// Saves the place typed and asks its weather; an empty box turns the
    /// weather off.
    fn choose_place(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self
            .overlay
            .forms
            .get(PLACE_BOX)
            .map(|input| input.read(cx).value().trim().to_owned())
            .unwrap_or_default();
        self.nav.weather_editing = false;
        self.overlay.forms.remove(PLACE_BOX);
        self.nav.focus.focus(window, cx);
        if typed.is_empty() {
            self.weather_off(cx);
            return;
        }
        self.prefs.set(PLACE, &typed);
        self.held.forget(&Answer::Weather);
        self.ask_weather(true, window, cx);
        cx.notify();
    }

    fn weather_off(&mut self, cx: &mut Context<Self>) {
        self.prefs.set(PLACE, Value::Null);
        self.nav.weather_asked = None;
        self.held.forget(&Answer::Weather);
        cx.notify();
    }

    pub(in crate::frontend) fn welcome_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // Welcome has no type-to-search to claim the keyboard when the window
        // opens on it with nothing focused, so the page takes it here; without
        // it Ctrl+digits, Ctrl+Tab and Ctrl+F do nothing until a click.
        if self.overlay.modal.is_none() && window.focused(cx).is_none() {
            let focus = self.nav.focus.clone();
            window.defer(cx, move |window, cx| {
                if window.focused(cx).is_none() {
                    focus.focus(window, cx);
                }
            });
        }
        let p = self.nav.palette;
        let stretch = bounce::Stretch::inside();
        let scroll = self.nav.welcome_scroll.clone();
        let hero = self.welcome_hero(cx);
        let attention = self.welcome_attention(cx);
        let actions = self.welcome_actions(cx);
        let cards = self.welcome_cards(cx);
        let weather = self.weather_card(window, cx);
        let recent = self.welcome_recent(cx);
        div()
            .size_full()
            .min_h_0()
            .px(px(12.))
            .child(bounce::bouncing(
                "welcome-bounce",
                &scroll,
                div()
                    .id("welcome-content")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .flex()
                    .justify_center()
                    .pr(px(scrollbar::SIZE))
                    .child(
                        div()
                            .w_full()
                            .max_w(px(CONTENT))
                            .min_w_0()
                            .pt(px(28.))
                            .pb(px(32.))
                            .flex()
                            .flex_col()
                            .gap(px(24.))
                            .child(hero)
                            .child(attention)
                            .child(actions)
                            .child(weather)
                            .child(cards)
                            .children(recent),
                    )
                    .child(
                        scrollbar::scrollbar("welcome-scrollbar", &scroll, p.dark)
                            .stretch(stretch.clone()),
                    ),
                &stretch,
            ))
            .into_any_element()
    }

    /// hask, the greeting, the date, and how things are.
    fn welcome_hero(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.nav.palette;
        let still = self.options.fixture.is_some();
        let epoch = self.nav.page_epoch;
        let face = self
            .nav
            .greeting_face
            .get_or_insert_with(|| cx.new(|_| crate::frontend::face::Face::intro(still)))
            .clone();
        face.update(cx, |face, cx| {
            face.show(MARK_SIZE, false);
            face.opened(epoch, cx);
        });
        let now =
            time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
        let mark = div()
            .id("welcome-mark")
            .flex_shrink_0()
            .cursor_pointer()
            .on_click(move |_, _, cx| face.update(cx, |face, cx| face.replay(cx)))
            .child(self.nav.greeting_face.clone().expect("made above"));
        div()
            .flex()
            .items_center()
            .gap(px(22.))
            .child(mark)
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(theme::font(28.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.ink)
                            .child(label(DayPart::at(now.hour()).key())),
                    )
                    .child(
                        div()
                            .text_size(theme::font(13.))
                            .text_color(p.muted)
                            .child(crate::regional::long_date(now)),
                    )
                    .child(
                        div()
                            .mt(px(6.))
                            .text_size(theme::font(14.))
                            .text_color(p.ink)
                            .child(self.welcome_summary()),
                    ),
            )
            .into_any_element()
    }

    /// One line: how the PC is doing, then the local server.
    fn welcome_summary(&self) -> String {
        let mut parts = Vec::new();
        if let Some(sys) = self.snapshot.as_ref().map(|s| &s.system) {
            let memory = if sys.mem_total > 0 {
                sys.mem_used as f64 / sys.mem_total as f64 * 100.
            } else {
                0.
            };
            parts.push(match Mood::of(sys.cpu, sys.mem_used, sys.mem_total) {
                Mood::Calm => label("shell.welcome.mood.calm"),
                Mood::Busy => tr!("shell.welcome.mood.busy", cpu = percent(f64::from(sys.cpu))),
                Mood::Crowded => tr!("shell.welcome.mood.crowded", percent = percent(memory)),
            });
        }
        if let Some(view) = self.held.dev_stack.get()
            && view.servers_of(Part::Web).next().is_some()
        {
            let running = view
                .servers_of(Part::Web)
                .any(|server| server.state == "running");
            parts.push(label(if running {
                "shell.welcome.stack.running"
            } else {
                "shell.welcome.stack.stopped"
            }));
        }
        parts.join(" ")
    }

    /// The cards: CPU, memory and up time, then the local server, its issues
    /// and AI; each leads to its page.
    fn welcome_cards(&self, cx: &mut Context<Self>) -> AnyElement {
        let missing = label("format.missing");
        let sys = self.snapshot.as_ref().map(|s| &s.system);
        let cpu = self.dash_tile(
            label("common.resource.cpu"),
            sys.map_or_else(|| missing.clone(), |s| percent(f64::from(s.cpu))),
            sys.map_or_else(String::new, |s| {
                tr!(
                    "shell.welcome.tile.processes",
                    count = theme::count(f64::from(s.process_count))
                )
            }),
            None,
        );
        let memory = self.dash_tile(
            label("common.resource.memory"),
            sys.filter(|s| s.mem_total > 0).map_or_else(
                || missing.clone(),
                |s| percent(s.mem_used as f64 / s.mem_total as f64 * 100.),
            ),
            sys.map_or_else(String::new, |s| {
                tr!(
                    "shell.welcome.tile.memoryOf",
                    used = theme::bytes(s.mem_used as f64, false),
                    total = theme::bytes(s.mem_total as f64, false)
                )
            }),
            None,
        );
        let uptime = self.dash_tile(
            label("shell.status.uptime"),
            sys.map_or_else(
                || missing.clone(),
                |s| crate::frontend::layout::status_uptime(s.uptime_ms as f64 / 1000.),
            ),
            label("shell.welcome.tile.uptimeNote"),
            None,
        );
        let servers = self.held.dev_stack.get().map(|view| {
            let servers = || view.servers_of(Part::Web);
            let running = servers().filter(|s| s.state == "running").count();
            (running, servers().count())
        });
        let localhost = self.dash_tile(
            label("shell.page.stack"),
            servers.map_or_else(
                || missing.clone(),
                |(running, _)| theme::count(running as f64),
            ),
            servers.map_or_else(String::new, |(_, total)| {
                tr!("stack.dash.ofRunning", total = total)
            }),
            None,
        );
        let found = self.held.dev_findings.get().map(Vec::len);
        let issues = self.dash_tile(
            label("stack.problems"),
            found.map_or_else(|| missing.clone(), |n| theme::count(n as f64)),
            label(match found {
                None => "stack.checking",
                Some(0) => "stack.noProblems",
                Some(_) => "stack.dash.seeIssues",
            }),
            None,
        );
        let programs = self.nav.ai_load.programs.len();
        let ai = self.dash_tile(
            label("shell.page.ai"),
            theme::count(programs as f64),
            label("shell.welcome.tile.aiPrograms"),
            None,
        );
        let link = |tile: Div, id: &'static str, page: Page, cx: &mut Context<Self>| {
            let hover = self.nav.palette.hover;
            tile.id(id)
                .flex_1()
                .flex_basis(px(0.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.act(FrontendAction::Page(page), window, cx);
                }))
                .into_any_element()
        };
        let row = |cards: Vec<AnyElement>| div().flex().gap(px(10.)).children(cards);
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(row(vec![
                link(cpu, "welcome-cpu", Page::Performance, cx),
                link(memory, "welcome-memory", Page::Performance, cx),
                link(uptime, "welcome-uptime", Page::Processes, cx),
            ]))
            .child(row(vec![
                link(localhost, "welcome-localhost", Page::Stack, cx),
                link(issues, "welcome-issues", Page::Stack, cx),
                link(ai, "welcome-ai", Page::Ai, cx),
            ]))
            .into_any_element()
    }

    /// The weather, or the way to turn it on.
    fn weather_card(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let p = self.nav.palette;
        let place = self.weather_place();
        let card = div()
            .id("welcome-weather")
            .flex()
            .items_center()
            .gap(px(16.))
            .px(px(16.))
            .py(px(12.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer);
        let small = |text: String| {
            div()
                .text_size(theme::font(12.))
                .text_color(p.muted)
                .child(text)
        };
        if self.nav.weather_editing
            && let Some(input) = self.overlay.forms.get(PLACE_BOX)
        {
            let field = self.text_field(
                input,
                widgets::input(input),
                label("shell.welcome.weather.placeholder").into(),
                true,
                window,
                cx,
            );
            let show = self
                .btn(
                    "welcome-weather-show",
                    label("shell.welcome.weather.show"),
                    None,
                    Tone::Accent,
                )
                .on_click(cx.listener(|this, _, window, cx| this.choose_place(window, cx)));
            return card
                .child(icon("CloudSunIcon", p.muted).size(px(28.)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(div().flex().gap(px(8.)).child(field.flex_1()).child(show))
                        .child(small(label("shell.welcome.weather.privacy"))),
                )
                .into_any_element();
        }
        let Some(place) = place else {
            let choose = self
                .btn(
                    "welcome-weather-choose",
                    label("shell.welcome.weather.choose"),
                    Some("CloudSunIcon"),
                    Tone::Plain,
                )
                .on_click(cx.listener(|this, _, window, cx| this.edit_weather(window, cx)));
            return card
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(theme::font(14.))
                                .text_color(p.ink)
                                .child(label("shell.welcome.weather.title")),
                        )
                        .child(small(label("shell.welcome.weather.off"))),
                )
                .child(choose)
                .into_any_element();
        };
        let change = self
            .btn(
                "welcome-weather-change",
                label("shell.welcome.weather.change"),
                None,
                Tone::Ghost,
            )
            .on_click(cx.listener(|this, _, window, cx| this.edit_weather(window, cx)));
        let off = self
            .btn(
                "welcome-weather-off",
                label("shell.welcome.weather.turnOff"),
                None,
                Tone::Ghost,
            )
            .on_click(cx.listener(|this, _, _, cx| this.weather_off(cx)));
        let actions = div().flex().gap(px(4.)).child(change).child(off);
        let told = self.held.weather.get().filter(|view| view.asked == place);
        let body = match told {
            Some(view) if view.state == WeatherState::Ready => self.weather_now(view),
            Some(view) if view.state == WeatherState::NotFound => {
                small(tr!("shell.welcome.weather.notFound", place = place)).into_any_element()
            }
            Some(_) => small(label("shell.welcome.weather.failed")).into_any_element(),
            None => small(label("shell.welcome.weather.reading")).into_any_element(),
        };
        card.child(div().flex_1().min_w_0().child(body))
            .child(actions)
            .into_any_element()
    }

    /// The temperature now, the sky, the day's range and the place.
    fn weather_now(&self, view: &WeatherView) -> AnyElement {
        let p = self.nav.palette;
        let sky = Sky::of(view.code);
        let degrees = |value: f64| {
            let unit = if view.fahrenheit { "°F" } else { "°C" };
            format!("{}{unit}", crate::regional::number!("{:.0}", value))
        };
        let place = if view.region.is_empty() {
            view.place.clone()
        } else {
            format!("{} · {}", view.place, view.region)
        };
        // Open-Meteo's terms ask for the source to be named (CC BY 4.0).
        let place = tr!("shell.welcome.weather.source", place = place);
        div()
            .flex()
            .items_center()
            .gap(px(14.))
            .child(icon(sky.icon(view.day), p.ink).size(px(32.)))
            .child(
                div()
                    .text_size(theme::font(26.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.ink)
                    .child(degrees(view.temperature)),
            )
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(theme::font(13.))
                            .text_color(p.ink)
                            .truncate()
                            .child(format!(
                                "{} · {}",
                                label(sky.key()),
                                tr!(
                                    "shell.welcome.weather.range",
                                    low = degrees(view.low),
                                    high = degrees(view.high)
                                )
                            )),
                    )
                    .child(
                        div()
                            .text_size(theme::font(12.))
                            .text_color(p.muted)
                            .truncate()
                            .child(place),
                    ),
            )
            .into_any_element()
    }
}

fn percent(value: f64) -> String {
    crate::regional::number!("{:.0}%", value)
}
