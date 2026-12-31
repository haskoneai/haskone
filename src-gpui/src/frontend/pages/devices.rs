//! The Routing page's Devices tab: the other devices on the local network as this PC
//! knows them (`net_devices` on the host), with cards for how many there
//! are, the router and this PC, then a table with the selected device's
//! pane. A device can be given a name of its own, kept in the preferences
//! by its hardware address. Nothing is sent to the devices unless the
//! switch for discovery (Get device details) is on: then Windows asks them
//! to describe themselves, each device online gets one ping, and their own
//! names, models, what they offer and how fast they answer show. The pane
//! also lists the programs on this PC connected to the selected device.

use super::desk::{DeskCell, DeskColumn, DeskGroup, DeskPane, DeskRow};
use super::*;
use crate::app_command::{AppCommand, RequestMeta};
use crate::frontend::layout::anchor_probe;
use crate::frontend::widgets::{self, Tone};
use argus_core::neighbours::{NetDevice, NetLook};
use argus_view_logic::net_devices::{Family, Kind, order_key};
use std::collections::BTreeMap;

const PAGE: &str = "devices";
/// The names the owner gave, by hardware address.
const NAMES: &str = "deviceNames";
/// The box for a new name, in `overlay.forms`.
const NAME_BOX: &str = "deviceName";
/// Whether the devices are asked about themselves (`discovery`); off by default.
const DISCOVERY: &str = "deviceDiscovery";
/// How often the table is read while the page shows.
const EVERY: Duration = Duration::from_secs(3);

fn column(name: String, width: Option<f32>, figures: bool, least: f32) -> DeskColumn {
    DeskColumn {
        name,
        width,
        figures,
        least,
    }
}

impl Desktop {
    pub(in crate::frontend) fn poll_devices(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .nav
            .devices_asked
            .is_some_and(|at| at.elapsed() < EVERY)
        {
            return;
        }
        self.nav.devices_asked = Some(Instant::now());
        self.poll_share(window, cx);
        // The pane lists this PC's connections to the selected device.
        if self.desk(PAGE).selected.is_some() {
            self.request(
                AppCommand::ListConnections,
                Some(Answer::Connections),
                RequestMeta::default(),
                window,
                cx,
            );
        }
        self.request(
            AppCommand::NetDevices {
                discover: self.device_discovery(),
            },
            Some(Answer::NetDevices),
            RequestMeta::default(),
            window,
            cx,
        );
    }

    fn device_discovery(&self) -> bool {
        self.prefs.get(DISCOVERY, false)
    }

    /// Turns discovery on or off and reads the list again at once.
    fn set_device_discovery(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        if on {
            self.prefs.set(DISCOVERY, true);
        } else {
            self.prefs.set(DISCOVERY, Value::Null);
        }
        self.nav.devices_asked = None;
        self.poll_devices(window, cx);
        cx.notify();
    }

    /// The switch in the page's header, only while on: while off, the note
    /// over the table carries the button, so it shows once.
    fn device_actions(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.device_discovery() {
            vec![self.discovery_button(false, cx)]
        } else {
            Vec::new()
        }
    }

    /// Get device details, or Stop getting details while on; `small` for
    /// the one in the note over the table.
    fn discovery_button(&self, small: bool, cx: &mut Context<Self>) -> AnyElement {
        let on = self.device_discovery();
        let tip = label("connections.devices.discoverNote");
        let text = label(if on {
            "connections.devices.discoverStop"
        } else {
            "connections.devices.discover"
        });
        let tone = if on { Tone::Accent } else { Tone::Plain };
        let id = if small {
            "device-discovery-note"
        } else {
            "device-discovery"
        };
        let button = if small {
            self.btn_small(id, text, Some("RadarIcon"), Tone::Accent)
        } else {
            self.btn(id, text, Some("RadarIcon"), tone)
        };
        div()
            .relative()
            .flex_shrink_0()
            .child(
                button
                    .tooltip(move |window, cx| {
                        widgets::wrapping_tooltip(tip.clone().into(), px(360.), window, cx)
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.set_device_discovery(!on, window, cx);
                    })),
            )
            .child(anchor_probe(id, self.nav.anchors.clone()))
            .into_any_element()
    }

    /// The note over the table, with Get device details at its end while
    /// it is off.
    fn device_note(&self, text: String, action: Option<AnyElement>) -> AnyElement {
        let p = self.nav.palette;
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(14.))
            .py(px(9.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .child(icon("InfoIcon", p.muted).size(px(16.)))
            .child(div().flex_1().min_w_0().text_color(p.muted).child(text))
            .children(action)
            .into_any_element()
    }

    fn device_names(&self) -> BTreeMap<String, String> {
        self.prefs.get(NAMES, BTreeMap::new())
    }

    /// The name a device shows: the owner's, the network's, or what it
    /// seems to be.
    fn device_name(&self, device: &NetDevice, names: &BTreeMap<String, String>) -> String {
        if let Some(own) = names.get(&device.mac).filter(|n| !n.trim().is_empty()) {
            return own.clone();
        }
        if !device.name.is_empty() {
            return device.name.clone();
        }
        if !device.model.is_empty() {
            return device.model.clone();
        }
        let kind = Kind::guess(
            device.router,
            device.private_mac,
            "",
            &device.maker,
            "",
            &device.told,
        );
        if kind != Kind::Router
            && let Some(family) = Family::of(&device.maker)
        {
            return match family {
                Family::GoogleCast => label("connections.devices.kind.googleCast"),
                Family::Amazon => label("connections.devices.kind.amazon"),
                Family::Roku => label("connections.devices.kind.roku"),
                Family::Sonos => label("connections.devices.kind.sonos"),
                Family::NetworkBox => tr!(
                    "connections.devices.kind.networkBox",
                    maker = device.maker.clone()
                ),
            };
        }
        match kind {
            Kind::Router => label("connections.devices.kind.router"),
            _ if !device.maker.is_empty() => {
                tr!(
                    "connections.devices.kind.made",
                    maker = device.maker.clone()
                )
            }
            Kind::Phone => label("connections.devices.kind.phone"),
            _ => label("connections.devices.kind.device"),
        }
    }

    /// The Type column's word for a kind.
    fn kind_label(kind: Kind) -> String {
        label(match kind {
            Kind::Router => "connections.devices.type.router",
            Kind::Phone => "connections.devices.type.phone",
            Kind::Computer => "connections.devices.type.computer",
            Kind::Printer => "connections.devices.type.printer",
            Kind::Screen => "connections.devices.type.screen",
            Kind::Speaker => "connections.devices.type.speaker",
            Kind::Cast => "connections.devices.type.cast",
            Kind::Network => "connections.devices.type.network",
            Kind::Device => "connections.devices.type.device",
        })
    }

    fn device_kind(&self, device: &NetDevice, shown: &str) -> Kind {
        Kind::guess(
            device.router,
            device.private_mac,
            shown,
            &device.maker,
            &device.model,
            &device.told,
        )
    }

    /// The tab's buttons and its table.
    pub(super) fn devices_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Vec<AnyElement>, AnyElement) {
        let look = self.held.net_devices.get().cloned();
        let answered = self.held.net_devices.came();
        let names = self.device_names();
        let mut devices: Vec<NetDevice> =
            look.as_ref().map(|l| l.devices.clone()).unwrap_or_default();
        devices.sort_by_key(|d| {
            order_key(
                d.router,
                d.online,
                d.addresses.first().map_or("", String::as_str),
            )
        });
        let rows = devices
            .iter()
            .map(|device| self.device_row(device, &names))
            .collect();
        let empty = if !answered {
            label("connections.devices.looking")
        } else if look.is_none() {
            label("connections.devices.unsupported")
        } else {
            label("connections.devices.none")
        };
        let groups = vec![DeskGroup {
            title: label("connections.devices.group"),
            rows,
            controls: Vec::new(),
            empty,
        }];
        let selected = self.desk(PAGE).selected.clone();
        let pane = selected
            .and_then(|mac| devices.iter().find(|d| d.mac == mac))
            .map(|device| self.device_pane(device, &names, window, cx));
        let columns = vec![
            column(
                label("connections.devices.type.title"),
                Some(130.),
                false,
                620.,
            ),
            column(label("connections.devices.address"), Some(150.), false, 0.),
            column(label("connections.devices.maker"), Some(190.), false, 720.),
            column(label("connections.devices.mac"), Some(160.), false, 1000.),
            column(label("stack.ai.keys.key"), Some(150.), false, 1160.),
            column(label("common.status"), Some(200.), false, 520.),
        ];
        let mut above: Vec<AnyElement> = self
            .desk_tiles(PAGE, self.device_tiles(look.as_ref(), &names), window)
            .into_iter()
            .collect();
        let note = if look.as_ref().is_some_and(|l| l.discovering) {
            "connections.devices.asking"
        } else if self.device_discovery() {
            "connections.devices.aboutDiscovery"
        } else {
            "connections.devices.about"
        };
        let get = (!self.device_discovery()).then(|| self.discovery_button(true, cx));
        above.push(self.device_note(label(note), get));
        let body = self.desk_table(PAGE, above, columns, groups, pane, window, cx);
        (self.device_actions(cx), body)
    }

    fn device_tiles(
        &self,
        look: Option<&NetLook>,
        names: &BTreeMap<String, String>,
    ) -> Vec<AnyElement> {
        let missing = label("format.missing");
        let devices = look.map(|l| l.devices.as_slice()).unwrap_or_default();
        let online = devices.iter().filter(|d| d.online).count();
        let private = devices.iter().filter(|d| d.private_mac).count();
        let router = devices.iter().find(|d| d.router);
        let own = look.and_then(|l| l.own.first().cloned());
        let figure = |count: usize| {
            if look.is_some() {
                theme::count(count as f64)
            } else {
                missing.clone()
            }
        };
        vec![
            self.dash_tile(
                label("connections.devices.tile.devices"),
                figure(devices.len()),
                tr!(
                    "connections.devices.tile.online",
                    count = theme::count(online as f64)
                ),
                None,
            )
            .into_any_element(),
            self.dash_tile(
                label("connections.devices.kind.router"),
                router
                    .and_then(|r| r.addresses.first().cloned())
                    .unwrap_or_else(|| missing.clone()),
                router.map_or_else(
                    || label("connections.devices.tile.noRouter"),
                    |r| self.device_name(r, names),
                ),
                None,
            )
            .into_any_element(),
            self.dash_tile(
                label("connections.devices.tile.thisPc"),
                own.unwrap_or_else(|| missing.clone()),
                label("connections.devices.tile.thisPcNote"),
                None,
            )
            .into_any_element(),
            self.dash_tile(
                label("connections.devices.tile.private"),
                figure(private),
                label("connections.devices.tile.privateNote"),
                None,
            )
            .into_any_element(),
        ]
    }

    fn device_state(device: &NetDevice) -> DeskCell {
        if device.online {
            DeskCell::state(label("connections.devices.online"), "ok")
        } else {
            let text = device.last_seen.map_or_else(
                || label("connections.devices.away"),
                |at| {
                    tr!(
                        "connections.devices.seen",
                        time = super::settings::short_time(at)
                    )
                },
            );
            DeskCell::state(text, "off")
        }
    }

    fn device_row(&self, device: &NetDevice, names: &BTreeMap<String, String>) -> DeskRow {
        let name = self.device_name(device, names);
        let kind = self.device_kind(device, &name);
        let address = device.addresses.first().cloned().unwrap_or_default();
        let mut terms = device.addresses.clone();
        terms.extend([
            Self::kind_label(kind),
            device.mac.clone(),
            device.maker.clone(),
            device.name.clone(),
            device.model.clone(),
        ]);
        DeskRow {
            nested: false,
            key: device.mac.clone(),
            icon: self.glyph(kind.icon()),
            name,
            cells: vec![
                DeskCell::text(Self::kind_label(kind)),
                DeskCell::text(address),
                if device.maker.is_empty() {
                    DeskCell::none()
                } else {
                    DeskCell::text(device.maker.clone())
                },
                DeskCell::text(device.mac.clone()),
                self.device_key(device)
                    .map_or_else(DeskCell::none, |k| DeskCell::text(k.name.clone())),
                Self::device_state(device),
            ],
            terms,
            button: None,
        }
    }

    fn device_pane(
        &mut self,
        device: &NetDevice,
        names: &BTreeMap<String, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> DeskPane {
        let name = self.device_name(device, names);
        let kind = self.device_kind(device, &name);
        let mut facts = Vec::new();
        for address in &device.addresses {
            facts.push((label("connections.devices.address"), address.clone()));
        }
        facts.push((label("connections.devices.mac"), device.mac.clone()));
        if !device.maker.is_empty() {
            facts.push((label("connections.devices.maker"), device.maker.clone()));
        }
        facts.push((
            label("connections.devices.type.title"),
            Self::kind_label(kind),
        ));
        if !device.model.is_empty() {
            facts.push((label("connections.devices.model"), device.model.clone()));
        }
        if !device.offers.is_empty() {
            let offers: Vec<String> = device
                .offers
                .iter()
                .filter_map(|offer| {
                    Some(label(match offer.as_str() {
                        "cast" => "connections.devices.offer.cast",
                        "airplay" => "connections.devices.offer.airplay",
                        "print" => "connections.devices.offer.print",
                        "firetv" => "connections.devices.offer.firetv",
                        "androidtv" => "connections.devices.offer.androidtv",
                        _ => return None,
                    }))
                })
                .collect();
            if !offers.is_empty() {
                facts.push((label("connections.devices.offers"), offers.join(", ")));
            }
        }
        if self.device_discovery() && device.online {
            facts.push((
                label("connections.devices.ping"),
                device.answer_ms.map_or_else(
                    || label("connections.devices.pingNone"),
                    |ms| {
                        tr!(
                            "connections.devices.pingMs",
                            ms = theme::count(f64::from(ms))
                        )
                    },
                ),
            ));
        }
        if let Some(talks) = self.device_talks(device) {
            facts.push((label("connections.devices.talks"), talks));
        }
        if !device.name.is_empty() && names.contains_key(&device.mac) {
            facts.push((
                label("connections.devices.networkName"),
                device.name.clone(),
            ));
        }
        if let Some(at) = device.first_seen {
            facts.push((
                label("connections.devices.firstSeen"),
                super::details::date_time(at as f64),
            ));
        }
        if let Some(at) = device.last_seen.filter(|_| !device.online) {
            facts.push((
                label("connections.devices.lastSeen"),
                super::details::date_time(at as f64),
            ));
        }
        if let Some(key) = self.device_key(device) {
            facts.push((label("stack.ai.keys.key"), key.name.clone()));
            facts.push((
                label("stack.share.requests"),
                theme::count(key.usage.requests_today as f64),
            ));
        }
        let mut more = vec![self.device_rename(device, window, cx)];
        if !device.router && self.share_look().is_some() && self.device_key(device).is_none() {
            let new = self
                .btn_small(
                    "device-key",
                    label("stack.share.deviceKey"),
                    Some("KeyIcon"),
                    Tone::Plain,
                )
                .on_click(cx.listener({
                    let name = name.clone();
                    move |this, _, window, cx| this.share_new_key(&name, window, cx)
                }))
                .into_any_element();
            more.push(self.desk_buttons(vec![new]));
        }
        if device.private_mac {
            more.push(self.desk_note(label("connections.devices.privateAbout"), false));
        }
        DeskPane {
            icon: self.glyph(kind.icon()),
            name,
            about: if device.online {
                label("connections.devices.online")
            } else {
                label("connections.devices.away")
            },
            facts,
            more,
        }
    }

    /// The sharing key it used last.
    fn device_key(&self, device: &NetDevice) -> Option<&crate::dev_page::ShareKey> {
        super::routing::key_of(&self.share_look()?.keys, &device.addresses)
    }

    /// The programs on this PC with connections to `device`, each with
    /// how many, as one line; `None` without any or before the
    /// connections were read.
    fn device_talks(&self, device: &NetDevice) -> Option<String> {
        let connections = self.net_lists.connections.as_deref()?;
        let processes = self
            .snapshot
            .as_deref()
            .map(|s| s.processes.as_slice())
            .unwrap_or_default();
        let mut by_program: BTreeMap<String, usize> = BTreeMap::new();
        for connection in connections {
            let Some(remote) = connection.remote_address.as_deref() else {
                continue;
            };
            if !device.addresses.iter().any(|a| a == remote) {
                continue;
            }
            let name = processes
                .iter()
                .find(|p| p.pid == connection.pid)
                .map_or_else(
                    || format!("PID {}", connection.pid),
                    |p| p.name.as_ref().to_owned(),
                );
            *by_program.entry(name).or_default() += 1;
        }
        if by_program.is_empty() {
            return None;
        }
        Some(
            by_program
                .into_iter()
                .map(|(name, count)| {
                    tr!(
                        "connections.devices.talksEach",
                        name = name,
                        count = theme::count(count as f64)
                    )
                })
                .collect::<Vec<_>>()
                .join(", "),
        )
    }

    /// The Rename button, or the box for the name while renaming.
    fn device_rename(
        &mut self,
        device: &NetDevice,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let renaming = self.nav.device_renaming.as_deref() == Some(device.mac.as_str());
        if renaming && let Some(input) = self.overlay.forms.get(NAME_BOX).cloned() {
            let field = self.text_field(
                &input,
                widgets::input(&input),
                label("connections.devices.namePlaceholder").into(),
                true,
                window,
                cx,
            );
            let save = self
                .btn_small(
                    "device-name-save",
                    label("connections.devices.save"),
                    None,
                    Tone::Accent,
                )
                .on_click(cx.listener(|this, _, window, cx| this.save_device_name(window, cx)))
                .into_any_element();
            let cancel = self
                .btn_small(
                    "device-name-cancel",
                    label("common.cancel"),
                    None,
                    Tone::Ghost,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.nav.device_renaming = None;
                    this.overlay.forms.remove(NAME_BOX);
                    this.nav.focus.focus(window, cx);
                    cx.notify();
                }))
                .into_any_element();
            return div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(field)
                .child(self.desk_buttons(vec![save, cancel]))
                .into_any_element();
        }
        let mac = device.mac.clone();
        let button = self
            .btn_small(
                "device-rename",
                label("connections.devices.rename"),
                Some("PencilIcon"),
                Tone::Plain,
            )
            .child(anchor_probe("device-rename", self.nav.anchors.clone()))
            .on_click(
                cx.listener(move |this, _, window, cx| this.rename_device(mac.clone(), window, cx)),
            )
            .into_any_element();
        self.desk_buttons(vec![button])
    }

    fn rename_device(&mut self, mac: String, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.device_names().get(&mac).cloned().unwrap_or_default();
        self.overlay.forms.remove(NAME_BOX);
        self.form(NAME_BOX, &current, window, cx);
        if let Some(input) = self.overlay.forms.get(NAME_BOX).cloned() {
            cx.subscribe_in(&input, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.save_device_name(window, cx);
                }
            })
            .detach();
            Self::focus_search_input(&input, window, cx);
        }
        self.nav.device_renaming = Some(mac);
        cx.notify();
    }

    /// Keeps the name typed; an empty box gives the device back the name
    /// the network gives it.
    fn save_device_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mac) = self.nav.device_renaming.take() else {
            return;
        };
        let typed = self
            .overlay
            .forms
            .remove(NAME_BOX)
            .map(|input| input.read(cx).value().trim().to_owned())
            .unwrap_or_default();
        let mut names = self.device_names();
        if typed.is_empty() {
            names.remove(&mac);
        } else {
            names.insert(mac, typed);
        }
        if names.is_empty() {
            self.prefs.set(NAMES, Value::Null);
        } else {
            self.prefs.set(NAMES, &names);
        }
        self.nav.focus.focus(window, cx);
        cx.notify();
    }
}
