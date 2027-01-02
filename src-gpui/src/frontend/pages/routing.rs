//! The Routing page's tabs for sharing haskone AI and the builds with the
//! network: Sharing (whether other devices can reach them, the address and
//! its QR code), Keys (one for each person or device, with its limits and
//! what it used) and Apps (the builds that are shared). Its fourth tab is
//! the devices on the network (`devices`). The gateway holds all of it
//! (`commands::dev_share`), so the dashboard in the browser shows the same.

use super::desk::{DeskCell, DeskColumn, DeskGroup, DeskPane, DeskRow, DeskTab};
use super::*;
use crate::app_command::{AppCommand, PendingCommand, RequestMeta};
use crate::commands::DevStackTarget;
use crate::dev_page::{ShareApp, ShareChange, ShareKey, ShareLook, ShareMade};
use crate::frontend::layout::anchor_probe;
use crate::frontend::widgets::{self, ButtonExt, Tone};
use haskone_core::share::client;

const PAGE: &str = "devices";
/// The row that stands for a key being made.
const NEW: &str = "new";
/// The boxes of a new key, in `overlay.forms`.
const NAME_BOX: &str = "shareName";
const REQUESTS_BOX: &str = "shareRequests";
const TOKENS_BOX: &str = "shareTokens";
/// The choices for when a key ends, in days; 0 is never.
const DAYS: [u64; 5] = [0, 1, 7, 30, 90];

/// What the page remembers of a key being made.
#[derive(Default)]
pub(in crate::frontend) struct Routing {
    days: u64,
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn time(seconds: u64) -> String {
    super::details::date_time(seconds as f64 * 1000.)
}

/// How a key stands, as a text and a tone.
fn standing(key: &ShareKey, now: u64) -> (&'static str, &'static str) {
    if key.revoked {
        ("stack.share.state.off", "off")
    } else if key.ended(now) {
        ("stack.share.state.ended", "warn")
    } else {
        ("stack.share.state.on", "ok")
    }
}

/// A limit as typed: digits, spaces and separators aside; none for no limit.
fn limit(text: &str) -> Option<u64> {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    digits.parse().ok().filter(|n| *n > 0)
}

/// The key a device at one of `addresses` used last.
pub(super) fn key_of<'a>(keys: &'a [ShareKey], addresses: &[String]) -> Option<&'a ShareKey> {
    keys.iter()
        .filter(|k| {
            k.usage
                .last_address
                .as_ref()
                .is_some_and(|at| addresses.contains(at))
        })
        .max_by_key(|k| k.usage.last_seen)
}

fn used(used: u64, most: Option<u64>) -> String {
    let count = super::ai_activity::short_count;
    most.map_or_else(
        || count(used),
        |most| format!("{} / {}", count(used), count(most)),
    )
}

/// A QR code on a white plate, so that a phone reads it in either theme.
fn qr_code(text: &str, size: f32) -> Option<AnyElement> {
    let (side, dark) = client::qr(text)?;
    let code = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            // Whole pixels, so that no line shows between two squares.
            let scale = window.scale_factor();
            let square = (f32::from(bounds.size.width) * scale / side as f32).floor() / scale;
            let inset = (f32::from(bounds.size.width) - square * side as f32) / 2.;
            let start = bounds.origin + point(px(inset), px(inset));
            for (y, row) in dark.chunks(side).enumerate() {
                let mut x = 0;
                while x < side {
                    let run = row[x..].iter().take_while(|d| **d).count();
                    if run > 0 {
                        let at = start + point(px(x as f32 * square), px(y as f32 * square));
                        let area = Bounds::new(at, size_of(run as f32 * square, square));
                        window.paint_quad(fill(area, gpui_kit::gpui::black()));
                    }
                    x += run.max(1);
                }
            }
        },
    )
    .size(px(size));
    Some(
        div()
            .p(px(12.))
            .flex_shrink_0()
            .rounded(px(8.))
            .bg(gpui_kit::gpui::white())
            .child(code)
            .into_any_element(),
    )
}

fn size_of(width: f32, height: f32) -> gpui_kit::gpui::Size<Pixels> {
    gpui_kit::gpui::size(px(width), px(height))
}

fn column(name: String, width: Option<f32>, figures: bool, least: f32) -> DeskColumn {
    DeskColumn {
        name,
        width,
        figures,
        least,
    }
}

impl Desktop {
    pub(in crate::frontend) fn routing_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (actions, body) = match self.desk(PAGE).tab {
            "keys" => (Vec::new(), self.share_keys(window, cx)),
            "apps" => (Vec::new(), self.share_apps(window, cx)),
            "devices" => self.devices_view(window, cx),
            _ => (Vec::new(), self.sharing(window, cx)),
        };
        let mut buttons = actions;
        if self.desk(PAGE).tab != "devices" {
            buttons.extend(self.share_switch(cx));
            let view = self.held.dev_stack.get();
            buttons.extend(self.ai_power(view, Tone::Plain, cx));
        }
        let tab = |key, icon| DeskTab {
            key,
            name: label(&format!("stack.share.tab.{key}")),
            icon,
            dot: key == "keys" && self.share_made().is_some(),
        };
        let tabs = vec![
            tab("sharing", "GlobeIcon"),
            tab("keys", "KeyIcon"),
            tab("apps", "LayersIcon"),
            tab("devices", "DevicesIcon"),
        ];
        self.desk_frame(PAGE, tabs, buttons, body, cx)
    }

    /// With every poll of the page: sharing, and the stack, which says
    /// whether haskone AI runs.
    pub(super) fn poll_share(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for (command, answer) in [
            (AppCommand::DevStack { diagnose: false }, Answer::DevStack),
            (AppCommand::DevShare, Answer::DevShare),
        ] {
            self.request(command, Some(answer), RequestMeta::default(), window, cx);
        }
    }

    pub(super) fn share_look(&self) -> Option<&ShareLook> {
        self.held.share.get()?.look.as_ref()
    }

    fn share_made(&self) -> Option<&ShareMade> {
        self.held.share.get()?.made.as_ref()
    }

    fn share_do(&mut self, change: ShareChange, window: &mut Window, cx: &mut Context<Self>) {
        self.request(
            AppCommand::DevShareChange { change },
            None,
            RequestMeta::default(),
            window,
            cx,
        );
        cx.notify();
    }

    fn share_changing(&self) -> bool {
        self.pending
            .values()
            .any(|p| matches!(p.command, PendingCommand::Unit("dev_share_change")))
    }

    /// Why there is nothing to show, when there is not: haskone AI is not
    /// set up, does not run, or has not answered.
    fn share_missing(&self) -> String {
        let router = haskone_core::catalog::ai_router_name();
        match self.held.dev_stack.get() {
            None => label("stack.checking"),
            Some(view) if !view.has_ai() => tr!("stack.share.noAi", router = router),
            Some(view) if view.ai_running && self.held.share.came() => {
                tr!("stack.share.noAnswer", router = router)
            }
            Some(view) if view.ai_running || view.ai_starting => label("stack.checking"),
            Some(_) => tr!("stack.share.aiOff", router = router),
        }
    }

    /// Share on this network, or Stop sharing.
    fn share_switch(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let look = self.share_look()?;
        let on = look.on;
        look.address.as_ref()?;
        let (text, glyph, tone) = if on {
            ("stack.share.stop", "StopIcon", Tone::Plain)
        } else {
            ("stack.share.start", "GlobeIcon", Tone::Accent)
        };
        let button = self
            .btn("share-switch", label(text), Some(glyph), tone)
            .inert_dimmed(self.share_changing())
            .on_click(cx.listener(move |this, _, window, cx| {
                let change = if on {
                    ShareChange::Off
                } else {
                    ShareChange::On
                };
                this.share_do(change, window, cx);
            }));
        Some(
            div()
                .relative()
                .child(button)
                .child(anchor_probe("share-switch", self.nav.anchors.clone()))
                .into_any_element(),
        )
    }

    /// An address with its name over it and Copy beside it.
    fn share_address(
        &self,
        id: &'static str,
        name: String,
        address: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let (value, what) = (address.clone(), name.clone());
        let copy = self
            .btn_small(id, label("common.edit.copy"), Some("CopyIcon"), Tone::Plain)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.copy_text(value.clone(), what.clone(), cx);
            }));
        div()
            .flex()
            .flex_col()
            .gap(px(3.))
            .child(
                div()
                    .text_size(theme::font(12.))
                    .text_color(p.muted)
                    .child(name),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .text_size(theme::font(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(address),
                    )
                    .child(copy),
            )
            .into_any_element()
    }

    fn share_tiles(&self) -> Vec<AnyElement> {
        let missing = label("format.missing");
        let look = self.share_look();
        let at = now();
        let working = look.map(|l| l.keys.iter().filter(|k| k.works(at)).count());
        let today =
            |figure: fn(&ShareKey) -> u64| look.map(|l| l.keys.iter().map(figure).sum::<u64>());
        let requests = today(|k| k.usage.requests_today);
        let tokens = today(|k| k.usage.tokens_today);
        let apps = look.map(|l| l.apps.iter().filter(|a| a.shared).count());
        let online = self
            .held
            .net_devices
            .get()
            .map(|l| l.devices.iter().filter(|d| d.online).count());
        let count =
            |n: Option<u64>| n.map_or_else(|| missing.clone(), super::ai_activity::short_count);
        let tile = |name: &str, figure: String, note: String| {
            self.dash_tile(label(name), figure, note, None)
                .into_any_element()
        };
        vec![
            tile(
                "stack.share.tile.keys",
                count(working.map(|n| n as u64)),
                label("stack.share.tile.keysNote"),
            ),
            tile(
                "stack.share.tile.requests",
                count(requests),
                tr!("stack.share.tile.tokens", count = count(tokens)),
            ),
            tile(
                "stack.share.tile.apps",
                count(apps.map(|n| n as u64)),
                label("stack.share.tile.appsNote"),
            ),
            tile(
                "connections.devices.tile.devices",
                count(online.map(|n| n as u64)),
                label("stack.share.tile.devicesNote"),
            ),
        ]
    }

    fn sharing(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = self.nav.palette;
        let router = haskone_core::catalog::ai_router_name();
        let look = self.share_look().cloned();
        let status = match &look {
            Some(look) if look.on => self.desk_status(
                label("stack.share.on"),
                "ok",
                tr!("stack.share.onNote", router = router),
            ),
            Some(_) => self.desk_status(
                label("stack.share.off"),
                "off",
                tr!("stack.share.offNote", router = router),
            ),
            None => self.desk_status(label("stack.share.off"), "off", self.share_missing()),
        };
        let tiles = self.desk_tiles(PAGE, self.share_tiles(), window);
        let card = look.map(|look| {
            let text = match (&look.address, &look.api) {
                (Some(address), Some(api)) => div()
                    .flex()
                    .flex_col()
                    .gap(px(16.))
                    .child(self.share_address(
                        "share-copy-address",
                        label("stack.share.address"),
                        address.clone(),
                        cx,
                    ))
                    .child(self.share_address(
                        "share-copy-api",
                        label("stack.share.api"),
                        api.clone(),
                        cx,
                    ))
                    .child(div().text_color(p.muted).child(label(if look.on {
                        "stack.share.scan"
                    } else {
                        "stack.share.firewall"
                    }))),
                _ => div()
                    .text_color(p.muted)
                    .child(label("stack.share.noNetwork")),
            };
            // The code opens the page; the key is asked for there.
            let code = look
                .address
                .as_ref()
                .filter(|_| look.on)
                .and_then(|address| qr_code(address, 200.));
            let keys = self
                .btn(
                    "share-new-key",
                    label("stack.share.newKey"),
                    Some("PlusIcon"),
                    if look.on && look.keys.is_empty() {
                        Tone::Accent
                    } else {
                        Tone::Plain
                    },
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.share_new_key("", window, cx);
                }));
            div()
                .flex()
                .flex_wrap()
                .gap(px(28.))
                .p(px(20.))
                .rounded(px(8.))
                .border_1()
                .border_color(p.stroke)
                .bg(p.layer)
                .children(code)
                .child(
                    text.flex_1()
                        .min_w(px(260.))
                        .child(div().flex().child(keys)),
                )
        });
        let scroll = self.section_rail(PAGE).scroll_handle();
        div()
            .id("sharing-content")
            .size_full()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .px(px(12.))
            .pb(px(12.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(status)
            .children(tiles)
            .children(card)
            .into_any_element()
    }

    /// The Keys tab with the boxes for a new key, named `name`.
    pub(super) fn share_new_key(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.clear_section_search(PAGE, window, cx);
        self.desk_open(PAGE, "keys", cx);
        self.nav.routing.days = 0;
        self.form(NAME_BOX, name, window, cx);
        self.form(REQUESTS_BOX, "", window, cx);
        self.form(TOKENS_BOX, "", window, cx);
        self.desk_select(PAGE, Some(NEW.into()));
        cx.notify();
    }

    fn share_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let changing = self.share_changing();
        let look = self.share_look().cloned();
        let at = now();
        let selected = self.desk(PAGE).selected.clone().unwrap_or_default();
        let mut controls = Vec::new();
        if look.is_some() {
            controls.push(
                self.btn_small(
                    "share-key-new",
                    label("stack.share.newKey"),
                    Some("PlusIcon"),
                    Tone::Plain,
                )
                .child(anchor_probe("share-key-new", self.nav.anchors.clone()))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.share_new_key("", window, cx);
                }))
                .into_any_element(),
            );
        }
        let keys = look.as_ref().map(|l| l.keys.as_slice()).unwrap_or_default();
        let mut rows = Vec::new();
        for key in keys {
            rows.push(self.share_key_row(key, at, changing, window, cx));
        }
        let pane = if let Some(made) = self.share_made().cloned() {
            Some(self.share_made_pane(&made, look.as_ref(), cx))
        } else if selected == NEW && look.is_some() {
            Some(self.share_new_pane(changing, window, cx))
        } else {
            keys.iter()
                .find(|k| k.id == selected)
                .map(|key| self.share_key_pane(key, at, changing, cx))
        };
        let groups = vec![DeskGroup {
            title: label("stack.share.tab.keys"),
            rows,
            controls,
            empty: if look.is_some() {
                label("stack.share.noKeys")
            } else {
                self.share_missing()
            },
        }];
        let columns = vec![
            column(label("stack.share.requests"), Some(130.), true, 0.),
            column(label("stack.share.tokens"), Some(140.), true, 640.),
            column(label("stack.share.lastUsed"), Some(130.), false, 860.),
            column(label("stack.share.ends"), Some(130.), false, 1000.),
            column(label("common.status"), Some(110.), false, 520.),
            column(label("stack.share.use"), Some(90.), true, 0.),
        ];
        let above = vec![self.desk_note(label("stack.share.keysAbout"), false)];
        self.desk_table(PAGE, above, columns, groups, pane, window, cx)
    }

    fn share_key_row(
        &self,
        key: &ShareKey,
        at: u64,
        changing: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> DeskRow {
        let (state, tone) = standing(key, at);
        let id = key.id.clone();
        let short = |at: Option<u64>, none: &str| match at {
            Some(at) => DeskCell::counted(super::settings::short_time(at as i64 * 1000), at as f64),
            None => DeskCell::pending(&label(none)),
        };
        DeskRow {
            nested: false,
            key: key.id.clone(),
            icon: self.glyph("KeyIcon"),
            name: key.name.clone(),
            terms: key.usage.addresses.clone(),
            cells: vec![
                DeskCell::counted(
                    used(key.usage.requests_today, key.requests_per_day),
                    key.usage.requests_today as f64,
                ),
                DeskCell::counted(
                    used(key.usage.tokens_today, key.tokens_per_day),
                    key.usage.tokens_today as f64,
                ),
                short(key.usage.last_seen, "stack.share.never"),
                short(key.expires, "stack.share.never"),
                DeskCell::state(label(state), tone),
                DeskCell::buttons(self.toggle(
                    format!("share-key-{id}"),
                    key.name.clone(),
                    !key.revoked,
                    changing,
                    move |this, on, window, cx| {
                        let id = id.clone();
                        this.share_do(ShareChange::Key { id, on }, window, cx)
                    },
                    window,
                    cx,
                )),
            ],
            button: None,
        }
    }

    fn share_key_pane(
        &self,
        key: &ShareKey,
        at: u64,
        changing: bool,
        cx: &mut Context<Self>,
    ) -> DeskPane {
        let (state, _) = standing(key, at);
        let never = || label("stack.share.never");
        let usage = &key.usage;
        let mut facts = vec![
            (
                label("stack.share.requests"),
                used(usage.requests_today, key.requests_per_day),
            ),
            (
                label("stack.share.tokens"),
                used(usage.tokens_today, key.tokens_per_day),
            ),
            (
                label("stack.share.inAll"),
                tr!(
                    "stack.ai.keys.used",
                    requests = theme::count(usage.requests as f64),
                    tokens = super::ai_activity::short_count(usage.tokens)
                ),
            ),
            (
                label("stack.share.lastUsed"),
                usage.last_seen.map_or_else(never, time),
            ),
        ];
        if !usage.addresses.is_empty() {
            facts.push((label("stack.share.from"), usage.addresses.join(", ")));
        }
        facts.push((label("stack.share.made"), time(key.made)));
        facts.push((
            label("stack.share.ends"),
            key.expires.map_or_else(never, time),
        ));
        let (id, name) = (key.id.clone(), key.name.clone());
        let remove = self
            .btn_small(
                "share-key-remove",
                label("stack.ai.keys.remove"),
                Some("TrashIcon"),
                Tone::Plain,
            )
            .inert_dimmed(changing)
            .on_click(cx.listener(move |this, _, window, cx| {
                let id = id.clone();
                this.ask(
                    label("stack.ai.keys.removeTitle"),
                    tr!("stack.share.removeAsk", name = name.clone()),
                    label("stack.ai.keys.remove"),
                    true,
                    move |this, window, cx| {
                        this.share_do(ShareChange::Remove { id: id.clone() }, window, cx)
                    },
                    window,
                    cx,
                )
            }));
        let mut more = Vec::new();
        let mut buttons = Vec::new();
        // The key is not kept, so its code can only be made anew.
        if key.works(at) {
            more.push(self.ai_pane_note(label("stack.share.renewNote")));
            let (id, name) = (key.id.clone(), key.name.clone());
            let renew = self
                .btn_small(
                    "share-key-renew",
                    label("stack.share.renew"),
                    Some("KeyIcon"),
                    Tone::Accent,
                )
                .child(anchor_probe("share-key-renew", self.nav.anchors.clone()))
                .inert_dimmed(changing)
                .on_click(cx.listener(move |this, _, window, cx| {
                    let id = id.clone();
                    this.ask(
                        label("stack.share.renewTitle"),
                        tr!("stack.share.renewAsk", name = name.clone()),
                        label("stack.share.renew"),
                        false,
                        move |this, window, cx| {
                            this.share_do(ShareChange::Renew { id: id.clone() }, window, cx)
                        },
                        window,
                        cx,
                    )
                }));
            buttons.push(renew.into_any_element());
        }
        buttons.push(remove.into_any_element());
        more.push(self.desk_buttons(buttons));
        DeskPane {
            icon: self.glyph("KeyIcon"),
            name: key.name.clone(),
            about: format!("{} · …{}", label(state), key.ends),
            facts,
            more,
        }
    }

    fn share_new_pane(&self, changing: bool, window: &Window, cx: &mut Context<Self>) -> DeskPane {
        let p = self.nav.palette;
        let mut more = Vec::new();
        let caption = |text: String| {
            div()
                .text_size(theme::font(12.))
                .text_color(p.muted)
                .child(text)
        };
        let field = |this: &Self, name: &str, title: &str, hint: String, cx: &App| {
            let input = this.overlay.forms.get(name)?;
            Some(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(caption(label(title)))
                    .child(this.text_field(
                        input,
                        widgets::input(input),
                        hint.into(),
                        true,
                        window,
                        cx,
                    ))
                    .into_any_element(),
            )
        };
        more.extend(field(
            self,
            NAME_BOX,
            "common.name",
            label("stack.share.nameHint"),
            cx,
        ));
        let chosen = self.nav.routing.days;
        let days = DAYS.map(|days| {
            let text = if days == 0 {
                label("stack.share.never")
            } else {
                days.to_string()
            };
            let tone = if days == chosen {
                Tone::Accent
            } else {
                Tone::Plain
            };
            self.btn_small(
                SharedString::from(format!("share-days-{days}")),
                text,
                None,
                tone,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.nav.routing.days = days;
                cx.notify();
            }))
            .into_any_element()
        });
        more.push(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(caption(label("stack.share.endsIn")))
                .child(self.desk_buttons(days.into()))
                .into_any_element(),
        );
        for (name, title) in [
            (REQUESTS_BOX, "stack.share.requestsDay"),
            (TOKENS_BOX, "stack.share.tokensDay"),
        ] {
            more.extend(field(self, name, title, label("stack.share.noLimit"), cx));
        }
        let make = self
            .btn_small(
                "share-key-make",
                label("stack.share.make"),
                Some("CheckIcon"),
                Tone::Accent,
            )
            .child(anchor_probe("share-key-make", self.nav.anchors.clone()))
            .inert_dimmed(changing)
            .on_click(cx.listener(|this, _, window, cx| {
                let mut typed = |name: &str| {
                    this.overlay
                        .forms
                        .remove(name)
                        .map(|input| input.read(cx).value().trim().to_owned())
                        .unwrap_or_default()
                };
                let (name, requests, tokens) =
                    (typed(NAME_BOX), typed(REQUESTS_BOX), typed(TOKENS_BOX));
                let days = this.nav.routing.days;
                this.desk_select(PAGE, None);
                this.share_do(
                    ShareChange::Make {
                        name,
                        days: Some(days).filter(|d| *d > 0),
                        requests_per_day: limit(&requests),
                        tokens_per_day: limit(&tokens),
                    },
                    window,
                    cx,
                );
            }));
        more.push(self.desk_buttons(vec![make.into_any_element()]));
        DeskPane {
            icon: self.glyph("KeyIcon"),
            name: label("stack.share.newKey"),
            about: String::new(),
            facts: Vec::new(),
            more,
        }
    }

    /// The key just made, shown until Done: its code signs a phone in.
    fn share_made_pane(
        &self,
        made: &ShareMade,
        look: Option<&ShareLook>,
        cx: &mut Context<Self>,
    ) -> DeskPane {
        let key = made.key.clone();
        let link = look
            .filter(|l| l.on)
            .and_then(|l| l.address.as_ref())
            .map(|address| client::guest_link(address, &key));
        let mut more = Vec::new();
        if let Some(code) = link.as_ref().and_then(|link| qr_code(link, 232.)) {
            more.push(div().flex().justify_center().child(code).into_any_element());
            more.push(self.ai_pane_note(label("stack.share.madeScan")));
        } else {
            more.push(self.ai_pane_note(label("stack.share.madeOff")));
        }
        // Readable too, for a device that can neither scan nor paste.
        more.push(self.ai_copied_text(key.clone(), true));
        let mut buttons = Vec::new();
        if let Some(link) = link {
            buttons.push(
                self.btn_small(
                    "share-made-link",
                    label("stack.share.copyLink"),
                    Some("CopyIcon"),
                    Tone::Accent,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.copy_text(link.clone(), label("stack.share.link"), cx);
                }))
                .into_any_element(),
            );
        }
        buttons.push(
            self.btn_small(
                "share-made-copy",
                label("stack.ai.keys.copy"),
                Some("CopyIcon"),
                Tone::Plain,
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.copy_text(key.clone(), label("stack.ai.keys.key"), cx);
            }))
            .into_any_element(),
        );
        buttons.push(
            self.btn_small(
                "share-made-done",
                label("stack.share.done"),
                Some("CheckIcon"),
                Tone::Plain,
            )
            .child(anchor_probe("share-made-done", self.nav.anchors.clone()))
            .on_click(cx.listener(|this, _, window, cx| {
                this.share_do(ShareChange::Done, window, cx);
            }))
            .into_any_element(),
        );
        more.push(self.desk_buttons(buttons));
        DeskPane {
            icon: self.glyph("KeyIcon"),
            name: made.entry.name.clone(),
            about: label("stack.share.madeOnce"),
            facts: Vec::new(),
            more,
        }
    }

    fn share_apps(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let changing = self.share_changing();
        let look = self.share_look().cloned();
        let selected = self.desk(PAGE).selected.clone().unwrap_or_default();
        let on = look.as_ref().is_some_and(|l| l.on);
        let apps = look.as_ref().map(|l| l.apps.as_slice()).unwrap_or_default();
        let mut rows = Vec::new();
        for app in apps {
            rows.push(self.share_app_row(app, on, changing, window, cx));
        }
        let pane = apps
            .iter()
            .find(|a| a.name == selected)
            .map(|app| self.share_app_pane(app, on, cx));
        let groups = vec![DeskGroup {
            title: label("stack.share.tab.apps"),
            rows,
            controls: Vec::new(),
            empty: if look.is_some() {
                label("stack.share.noApps")
            } else {
                self.share_missing()
            },
        }];
        let columns = vec![
            column(label("common.status"), Some(190.), false, 520.),
            column(
                label("connections.devices.address"),
                Some(230.),
                false,
                680.,
            ),
            column(label("stack.share.share"), Some(100.), true, 0.),
        ];
        let mut above = vec![self.desk_note(label("stack.share.appsAbout"), false)];
        if look
            .as_ref()
            .is_some_and(|l| !l.apps.is_empty() && !l.apps_firewall)
        {
            above.push(self.desk_note(label("stack.share.appsFirewall"), false));
        }
        self.desk_table(PAGE, above, columns, groups, pane, window, cx)
    }

    fn share_app_state(app: &ShareApp, on: bool) -> (&'static str, &'static str) {
        match (app.shared, on) {
            (false, _) => ("stack.share.app.here", "off"),
            (true, true) => ("stack.share.app.shared", "ok"),
            (true, false) => ("stack.share.app.waits", "warn"),
        }
    }

    fn share_app_row(
        &self,
        app: &ShareApp,
        on: bool,
        changing: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> DeskRow {
        let (state, tone) = Self::share_app_state(app, on);
        let name = app.name.clone();
        DeskRow {
            nested: false,
            key: app.name.clone(),
            icon: self.glyph("GlobeIcon"),
            name: app.name.clone(),
            terms: vec![app.kind.clone()],
            cells: vec![
                DeskCell::state(label(state), tone),
                app.address
                    .clone()
                    .filter(|_| app.shared)
                    .map_or_else(DeskCell::none, DeskCell::text),
                DeskCell::buttons(self.toggle(
                    format!("share-app-{name}"),
                    name.clone(),
                    app.shared,
                    changing,
                    move |this, on, window, cx| {
                        let name = name.clone();
                        this.share_do(ShareChange::App { name, on }, window, cx)
                    },
                    window,
                    cx,
                )),
            ],
            button: None,
        }
    }

    fn share_app_pane(&self, app: &ShareApp, on: bool, cx: &mut Context<Self>) -> DeskPane {
        let (state, _) = Self::share_app_state(app, on);
        let address = app.address.clone().filter(|_| app.shared);
        let mut more = Vec::new();
        if let Some(address) = &address {
            if let Some(code) = on.then(|| qr_code(address, 200.)).flatten() {
                more.push(div().flex().justify_center().child(code).into_any_element());
            }
            let (value, target) = (address.clone(), address.clone());
            let copy = self
                .btn_small(
                    "share-app-copy",
                    label("common.edit.copy"),
                    Some("CopyIcon"),
                    Tone::Plain,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.copy_text(value.clone(), label("connections.devices.address"), cx);
                }));
            let open = self
                .btn_small(
                    "share-app-open",
                    label("stack.open"),
                    Some("ExternalIcon"),
                    Tone::Plain,
                )
                .inert_dimmed(!on)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.stack_open(DevStackTarget::Address(target.clone()), window, cx)
                }));
            more.push(self.desk_buttons(vec![copy.into_any_element(), open.into_any_element()]));
        }
        DeskPane {
            icon: self.glyph("GlobeIcon"),
            name: app.name.clone(),
            about: label(state),
            facts: address
                .map(|a| (label("connections.devices.address"), a))
                .into_iter()
                .collect(),
            more,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{key_of, limit, standing};
    use crate::dev_page::ShareKey;

    #[test]
    fn a_limit_is_read_as_people_type_it() {
        assert_eq!(limit("100"), Some(100));
        assert_eq!(limit("50 000"), Some(50_000));
        assert_eq!(limit("50,000"), Some(50_000));
        for none in ["", "0", "no"] {
            assert_eq!(limit(none), None);
        }
    }

    #[test]
    fn a_key_that_is_off_says_so_before_its_end() {
        let mut key = ShareKey {
            expires: Some(100),
            ..ShareKey::default()
        };
        assert_eq!(standing(&key, 50).1, "ok");
        assert_eq!(standing(&key, 100).1, "warn");
        key.revoked = true;
        assert_eq!(standing(&key, 100).1, "off");
    }

    #[test]
    fn a_device_has_the_key_last_used_from_its_address() {
        let key = |id: &str, at: &str, seen| {
            let mut key = ShareKey {
                id: id.into(),
                ..ShareKey::default()
            };
            key.usage.last_address = Some(at.into());
            key.usage.last_seen = Some(seen);
            key
        };
        let keys = [
            key("a", "192.0.2.7", 10),
            key("b", "192.0.2.7", 20),
            key("c", "192.0.2.8", 30),
        ];
        let at = |a: &str| key_of(&keys, &[a.to_owned()]).map(|k| k.id.as_str());
        assert_eq!(at("192.0.2.7"), Some("b"));
        assert_eq!(at("192.0.2.9"), None);
    }
}
