//! The Devices page's list: the neighbour table (`argus_core::neighbours`)
//! read on each ask, with what this run of haskone remembers on top. A
//! device keeps its first and last time seen, stays listed after it drops
//! out of the table (as not seen lately), and gets the name the network
//! gives its address, looked up in the background so an ask never waits on
//! it. Nothing is saved.
//!
//! With discovery on (the page's switch), Windows also asks the local
//! network what is on it (`argus_core::discovery`), in the background and
//! at most every few minutes; what the devices say about themselves (their
//! owners' names, models, makers and what they offer) is laid over the
//! list, with how fast each device online answers one ping. Off, nothing is
//! sent to the devices, and what they said is forgotten.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use argus_core::discovery::{self, Announced};
use argus_core::neighbours::{NetDevice, NetLook};

/// How long a name, or the lack of one, stands before it is asked again.
const NAME_KEPT: Duration = Duration::from_secs(30 * 60);
/// How long what the devices said stands before they are asked again.
const DISCOVERY_KEPT: Duration = Duration::from_secs(5 * 60);

#[derive(Default)]
struct Kept {
    /// Every device seen since haskone started, by hardware address.
    devices: HashMap<String, NetDevice>,
    /// Names by address: `None` while the lookup runs or found nothing.
    names: HashMap<String, (Option<String>, Instant)>,
    /// What the devices said, the last time they were asked.
    announced: Vec<Announced>,
    /// Their ping times by IPv4 address, from the same round: `None` for
    /// no answer.
    pings: HashMap<String, Option<u32>>,
    /// When they were last asked; `None` with discovery off.
    asked: Option<Instant>,
    /// Discovery is running now.
    asking: bool,
}

static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// The devices on the networks that lead somewhere, as this PC knows them;
/// `None` where the system has no neighbour table to read.
pub(crate) fn look(discover: bool) -> Option<NetLook> {
    #[cfg(windows)]
    {
        use argus_core::neighbours;
        let routes = neighbours::default_routes();
        let interfaces: Vec<u32> = routes.iter().map(|(interface, _)| *interface).collect();
        let found = neighbours::group(&neighbours::table(), &routes);
        let mut own: Vec<String> = neighbours::own_addresses(&interfaces)
            .into_iter()
            .filter(|address| !address.is_loopback())
            .map(|address| address.to_string())
            .collect();
        own.sort_by_key(|a| (a.contains(':'), a.clone()));
        own.dedup();
        Some(merge(found, own, now_ms(), discover))
    }
    #[cfg(not(windows))]
    {
        let _ = discover;
        None
    }
}

/// What the table shows now, joined with what was seen before, and with
/// discovery on, what the devices said.
fn merge(found: Vec<NetDevice>, own: Vec<String>, now: i64, discover: bool) -> NetLook {
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let kept = kept.get_or_insert_with(Kept::default);
    // A device that dropped out of the table is no longer online.
    for device in kept.devices.values_mut() {
        if !found.iter().any(|d| d.mac == device.mac) {
            device.online = false;
        }
    }
    for mut device in found {
        let before = kept.devices.get(&device.mac);
        device.first_seen = before.and_then(|b| b.first_seen).or(Some(now));
        device.last_seen = if device.online {
            Some(now)
        } else {
            before.and_then(|b| b.last_seen)
        };
        kept.devices.insert(device.mac.clone(), device);
    }
    let mut devices: Vec<NetDevice> = kept.devices.values().cloned().collect();
    for device in &mut devices {
        if let Some(address) = device.addresses.first().cloned() {
            device.name = name_of(&mut kept.names, &address);
        }
    }
    if discover {
        if !kept.asking && kept.asked.is_none_or(|at| at.elapsed() >= DISCOVERY_KEPT) {
            kept.asking = true;
            kept.asked = Some(Instant::now());
            let targets = devices
                .iter()
                .filter(|d| d.online)
                .filter_map(|d| d.addresses.iter().find(|a| !a.contains(':')).cloned())
                .collect();
            ask_devices(targets);
        }
        announce(&mut devices, &kept.announced);
        for device in &mut devices {
            device.answer_ms = device
                .addresses
                .iter()
                .find_map(|a| kept.pings.get(a).copied())
                .flatten();
        }
    } else {
        kept.announced.clear();
        kept.pings.clear();
        kept.asked = None;
    }
    devices.sort_by(|a, b| a.mac.cmp(&b.mac));
    NetLook {
        devices,
        own,
        discovering: discover && kept.asking,
    }
}

/// Lays what the devices said over the list: the owner's name before the
/// network's, the model, a maker for a made-up hardware address, and what
/// the device says it is.
fn announce(devices: &mut [NetDevice], announced: &[Announced]) {
    for device in devices {
        let answers = discovery::about(announced, &device.mac, &device.addresses);
        if answers.is_empty() {
            continue;
        }
        let said = discovery::sum(&answers);
        if !said.name.is_empty() {
            device.name = said.name;
        }
        device.model = said.model;
        if device.maker.is_empty() {
            device.maker = said.maker;
        }
        device.told = said.told.word().to_owned();
        device.offers = said.offers.iter().map(|o| (*o).to_owned()).collect();
    }
}

/// Asks the network on a thread of its own, and pings `targets` (IPv4
/// addresses) meanwhile; the answers land in `KEPT`.
fn ask_devices(targets: Vec<String>) {
    let started = std::thread::Builder::new()
        .name("device-discovery".into())
        .spawn(move || {
            let (announced, pings) = std::thread::scope(|scope| {
                let pings = scope.spawn(|| ping_all(&targets));
                let announced = discovery::ask();
                (announced, pings.join().unwrap_or_default())
            });
            let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(kept) = kept.as_mut() {
                kept.asking = false;
                // Turned off meanwhile: forget it.
                if kept.asked.is_some() {
                    kept.announced = announced;
                    kept.pings = pings;
                }
            }
        });
    if started.is_err() {
        let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(kept) = kept.as_mut() {
            kept.asking = false;
        }
    }
}

/// One ping to each address, a few at a time; a second at most each.
fn ping_all(targets: &[String]) -> HashMap<String, Option<u32>> {
    const AT_ONCE: usize = 8;
    let wait = Duration::from_secs(1);
    let mut times = HashMap::new();
    for chunk in targets.chunks(AT_ONCE) {
        std::thread::scope(|scope| {
            let asked: Vec<_> = chunk
                .iter()
                .filter_map(|text| Some((text, text.parse::<std::net::Ipv4Addr>().ok()?)))
                .map(|(text, address)| {
                    (
                        text,
                        scope.spawn(move || argus_core::ping::answer(address, wait)),
                    )
                })
                .collect();
            for (text, answer) in asked {
                times.insert(text.clone(), answer.join().ok().flatten());
            }
        });
    }
    times
}

/// The name kept for `address`, starting a lookup when there is none yet or
/// it is old.
fn name_of(names: &mut HashMap<String, (Option<String>, Instant)>, address: &str) -> String {
    let fresh = names
        .get(address)
        .is_some_and(|(_, at)| at.elapsed() < NAME_KEPT);
    if !fresh {
        let before = names.get(address).and_then(|(name, _)| name.clone());
        names.insert(address.to_owned(), (before, Instant::now()));
        ask_name(address.to_owned());
    }
    names
        .get(address)
        .and_then(|(name, _)| name.clone())
        .unwrap_or_default()
}

fn ask_name(address: String) {
    #[cfg(windows)]
    {
        let Ok(at) = address.parse::<std::net::IpAddr>() else {
            return;
        };
        let _ = std::thread::Builder::new()
            .name("device-name".into())
            .spawn(move || {
                let name = argus_core::neighbours::reverse_name(at).map(|name| tidy_name(&name));
                let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(kept) = kept.as_mut() {
                    kept.names.insert(address, (name, Instant::now()));
                }
            });
    }
    #[cfg(not(windows))]
    let _ = address;
}

/// A host name without the network's own suffix (`.lan`, `.home`, …).
fn tidy_name(name: &str) -> String {
    let name = name.trim_end_matches('.');
    match name.split_once('.') {
        Some((host, _)) if !host.is_empty() => host.to_owned(),
        _ => name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::{announce, merge, tidy_name};
    use argus_core::discovery::{Announced, Told};
    use argus_core::neighbours::NetDevice;

    fn device(mac: &str, online: bool) -> NetDevice {
        NetDevice {
            mac: mac.into(),
            addresses: Vec::new(),
            online,
            ..NetDevice::default()
        }
    }

    #[test]
    fn devices_keep_their_first_sight_and_stay_after_leaving() {
        let first = merge(
            vec![device("02:00:5e:00:00:01", true)],
            Vec::new(),
            1_000,
            false,
        );
        let seen = &first.devices[0];
        assert_eq!(
            (seen.first_seen, seen.last_seen),
            (Some(1_000), Some(1_000))
        );
        let later = merge(
            vec![device("02:00:5e:00:00:02", true)],
            Vec::new(),
            5_000,
            false,
        );
        let left = later
            .devices
            .iter()
            .find(|d| d.mac == "02:00:5e:00:00:01")
            .unwrap();
        assert!(!left.online);
        assert_eq!(
            (left.first_seen, left.last_seen),
            (Some(1_000), Some(1_000))
        );
    }

    #[test]
    fn what_devices_say_is_laid_over_the_list() {
        let mut devices = vec![
            NetDevice {
                mac: "02:00:5e:00:53:57".into(),
                addresses: vec!["192.0.2.57".into()],
                private_mac: true,
                name: "tv-0123".into(),
                ..NetDevice::default()
            },
            NetDevice {
                mac: "00:00:5e:00:53:10".into(),
                addresses: vec!["192.0.2.10".into()],
                maker: "Contoso".into(),
                ..NetDevice::default()
            },
        ];
        let announced = vec![Announced {
            addresses: vec!["192.0.2.57".parse().unwrap()],
            group: "a".into(),
            name: "Den TV".into(),
            model: "Fabrikam 4K".into(),
            maker: "Fabrikam".into(),
            told: Told::Screen,
            offers: vec!["airplay", "cast"],
        }];
        announce(&mut devices, &announced);
        let tv = &devices[0];
        assert_eq!(
            (
                tv.name.as_str(),
                tv.model.as_str(),
                tv.maker.as_str(),
                tv.told.as_str()
            ),
            ("Den TV", "Fabrikam 4K", "Fabrikam", "screen")
        );
        assert_eq!(tv.offers, ["airplay", "cast"]);
        assert_eq!(devices[1].name, "");
        assert_eq!(devices[1].maker, "Contoso");
    }

    #[test]
    fn names_lose_the_network_suffix() {
        assert_eq!(tidy_name("printer.lan."), "printer");
        assert_eq!(tidy_name("nas"), "nas");
    }
}
