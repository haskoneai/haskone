//! The other devices on the local network, as this PC knows them: the
//! system's neighbour table (what `arp -a` shows), read with normal rights
//! and without sending anything. A device that has not talked to this PC
//! lately is not in it.
//!
//! Only networks with a default route count, so that the internal switches
//! of WSL, Hyper-V and VPNs stay out; multicast and broadcast entries and
//! incomplete ones are left out too.

use std::net::IpAddr;

use serde::{Deserialize, Serialize};

/// One device: every address seen with one hardware address.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NetDevice {
    /// The hardware address, `aa:bb:cc:dd:ee:ff`: the device's key.
    pub mac: String,
    /// IPv4 first, then IPv6.
    pub addresses: Vec<String>,
    /// The network's way out: a default route goes through it.
    pub router: bool,
    /// Heard from lately; otherwise only remembered by the table.
    pub online: bool,
    /// A hardware address the device made up (the locally administered
    /// bit), as phones and laptops do for privacy on each network.
    pub private_mac: bool,
    /// The name the network gives it, when it gives one; with discovery
    /// on, the name its owner gave it, when it says (`discovery`).
    pub name: String,
    /// Its model, when it says (discovery only).
    pub model: String,
    /// What it says it is (`discovery::Told::word`): empty when it does not.
    pub told: String,
    /// Who made its network hardware, from the address's first three
    /// bytes; empty for a made-up address or one not in the registry. With
    /// discovery on, a device with a made-up address may say who made it.
    pub maker: String,
    /// What it offers on the network, as its answers say (discovery
    /// only): `cast`, `airplay`, `print`, `firetv`, `androidtv`.
    pub offers: Vec<String>,
    /// How fast it answered a ping, in milliseconds (discovery only):
    /// `None` when it did not answer or was not asked.
    pub answer_ms: Option<u32>,
    /// Unix milliseconds: first and last seen since haskone started
    /// watching.
    pub first_seen: Option<i64>,
    pub last_seen: Option<i64>,
}

/// The local network as seen from this PC.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NetLook {
    pub devices: Vec<NetDevice>,
    /// This PC's own addresses on those networks.
    pub own: Vec<String>,
    /// Discovery is asking the devices now (`discovery`).
    pub discovering: bool,
}

/// One row of the neighbour table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Neighbour {
    pub address: IpAddr,
    pub mac: [u8; 6],
    pub interface: u32,
    pub online: bool,
}

/// Whether a row names a device: a unicast address with a real hardware
/// address.
pub fn wanted(address: &IpAddr, mac: &[u8; 6]) -> bool {
    let group = mac[0] & 1 == 1;
    let zero = mac.iter().all(|b| *b == 0);
    let unicast = match address {
        IpAddr::V4(v4) => !(v4.is_multicast() || v4.is_broadcast() || v4.is_unspecified()),
        IpAddr::V6(v6) => !(v6.is_multicast() || v6.is_unspecified()),
    };
    unicast && !group && !zero && !address.is_loopback()
}

pub fn mac_text(mac: &[u8; 6]) -> String {
    mac.iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(":")
}

/// The rows by device, on the networks that lead somewhere: `routes` are
/// the interfaces with a default route and the routers they go through.
pub fn group(rows: &[Neighbour], routes: &[(u32, IpAddr)]) -> Vec<NetDevice> {
    let mut devices: Vec<NetDevice> = Vec::new();
    for row in rows {
        let routed = routes
            .iter()
            .any(|(interface, _)| *interface == row.interface);
        if !routed || !wanted(&row.address, &row.mac) {
            continue;
        }
        let mac = mac_text(&row.mac);
        let router = routes.iter().any(|(_, via)| *via == row.address);
        let at = match devices.iter().position(|d| d.mac == mac) {
            Some(at) => at,
            None => {
                let private_mac = row.mac[0] & 2 == 2;
                devices.push(NetDevice {
                    mac,
                    private_mac,
                    maker: if private_mac {
                        String::new()
                    } else {
                        maker(&row.mac).unwrap_or_default().to_owned()
                    },
                    ..NetDevice::default()
                });
                devices.len() - 1
            }
        };
        let device = &mut devices[at];
        device.router |= router;
        device.online |= row.online;
        let text = row.address.to_string();
        if !device.addresses.contains(&text) {
            device.addresses.push(text);
        }
    }
    for device in &mut devices {
        device
            .addresses
            .sort_by_key(|a| (a.contains(':'), a.clone()));
    }
    devices
}

/// The registry of hardware makers by the first three bytes of an address
/// (`scripts/makers.mjs` builds it from the IEEE's list).
const MAKERS: &str = include_str!("makers.txt");

/// Who made the hardware with this address, when the registry knows.
pub fn maker(mac: &[u8; 6]) -> Option<&'static str> {
    static TABLE: std::sync::OnceLock<Vec<(u32, &'static str)>> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        MAKERS
            .lines()
            .filter_map(|line| {
                let (prefix, name) = line.split_once('\t')?;
                Some((u32::from_str_radix(prefix, 16).ok()?, name))
            })
            .collect()
    });
    let prefix = u32::from_be_bytes([0, mac[0], mac[1], mac[2]]);
    table
        .binary_search_by_key(&prefix, |(at, _)| *at)
        .ok()
        .map(|at| table[at].1)
}

#[cfg(windows)]
pub use native::{default_routes, own_addresses, reverse_name, table};

#[cfg(windows)]
mod native {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

    use windows::Win32::Foundation::NO_ERROR;
    use windows::Win32::NetworkManagement::IpHelper::{
        FreeMibTable, GetIpForwardTable2, GetIpNetTable2, GetUnicastIpAddressTable,
        MIB_IPFORWARD_TABLE2, MIB_IPNET_TABLE2, MIB_UNICASTIPADDRESS_TABLE,
    };
    use windows::Win32::Networking::WinSock::{
        AF_INET, AF_INET6, AF_UNSPEC, GetNameInfoW, NI_NAMEREQD, SOCKADDR, SOCKADDR_IN,
        SOCKADDR_IN6, SOCKADDR_INET, WSADATA, WSAStartup, socklen_t,
    };

    use super::Neighbour;

    /// Neighbour states that mean the device answered lately: probe, delay,
    /// reachable and permanent.
    const ONLINE: [i32; 4] = [2, 3, 5, 6];
    /// Unreachable and incomplete: no device behind it.
    const GONE: [i32; 2] = [0, 1];

    fn address(at: &SOCKADDR_INET) -> Option<IpAddr> {
        // SAFETY: the family says which member of the union is set.
        unsafe {
            if at.si_family == AF_INET {
                let raw = at.Ipv4.sin_addr.S_un.S_addr;
                Some(IpAddr::V4(Ipv4Addr::from(u32::from_be(raw))))
            } else if at.si_family == AF_INET6 {
                Some(IpAddr::V6(Ipv6Addr::from(at.Ipv6.sin6_addr.u.Byte)))
            } else {
                None
            }
        }
    }

    pub fn table() -> Vec<Neighbour> {
        let mut table: *mut MIB_IPNET_TABLE2 = std::ptr::null_mut();
        // SAFETY: the table is read within its length and freed once.
        unsafe {
            if GetIpNetTable2(AF_UNSPEC, &mut table) != NO_ERROR || table.is_null() {
                return Vec::new();
            }
            let rows =
                std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
            let out = rows
                .iter()
                .filter(|row| row.PhysicalAddressLength == 6 && !GONE.contains(&row.State.0))
                .filter_map(|row| {
                    let mut mac = [0u8; 6];
                    mac.copy_from_slice(&row.PhysicalAddress[..6]);
                    Some(Neighbour {
                        address: address(&row.Address)?,
                        mac,
                        interface: row.InterfaceIndex,
                        online: ONLINE.contains(&row.State.0),
                    })
                })
                .collect();
            FreeMibTable(table.cast());
            out
        }
    }

    /// The interfaces with a default route, with the router each goes
    /// through.
    pub fn default_routes() -> Vec<(u32, IpAddr)> {
        let mut table: *mut MIB_IPFORWARD_TABLE2 = std::ptr::null_mut();
        // SAFETY: as in `table`.
        unsafe {
            if GetIpForwardTable2(AF_UNSPEC, &mut table) != NO_ERROR || table.is_null() {
                return Vec::new();
            }
            let rows =
                std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
            let out = rows
                .iter()
                .filter(|row| row.DestinationPrefix.PrefixLength == 0)
                .filter_map(|row| Some((row.InterfaceIndex, address(&row.NextHop)?)))
                .filter(|(_, via)| !via.is_unspecified())
                .collect();
            FreeMibTable(table.cast());
            out
        }
    }

    /// This PC's addresses on `interfaces`.
    pub fn own_addresses(interfaces: &[u32]) -> Vec<IpAddr> {
        let mut table: *mut MIB_UNICASTIPADDRESS_TABLE = std::ptr::null_mut();
        // SAFETY: as in `table`.
        unsafe {
            if GetUnicastIpAddressTable(AF_UNSPEC, &mut table) != NO_ERROR || table.is_null() {
                return Vec::new();
            }
            let rows =
                std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize);
            let out = rows
                .iter()
                .filter(|row| interfaces.contains(&row.InterfaceIndex))
                .filter_map(|row| address(&row.Address))
                .collect();
            FreeMibTable(table.cast());
            out
        }
    }

    /// The name the network gives an address (DNS, then NetBIOS and
    /// LLMNR); this can take a few seconds, so it never runs on the UI
    /// thread.
    pub fn reverse_name(at: IpAddr) -> Option<String> {
        static STARTED: std::sync::Once = std::sync::Once::new();
        STARTED.call_once(|| {
            let mut data = WSADATA::default();
            // SAFETY: Winsock counts its starts; this one is never undone.
            let _ = unsafe { WSAStartup(0x0202, &mut data) };
        });
        let mut name = [0u16; 256];
        // SAFETY: the address structures live through the call.
        let code = unsafe {
            match at {
                IpAddr::V4(v4) => {
                    let mut raw = SOCKADDR_IN {
                        sin_family: AF_INET,
                        ..Default::default()
                    };
                    raw.sin_addr.S_un.S_addr = u32::from(v4).to_be();
                    GetNameInfoW(
                        (&raw as *const SOCKADDR_IN).cast::<SOCKADDR>(),
                        socklen_t(size_of::<SOCKADDR_IN>() as i32),
                        Some(&mut name),
                        None,
                        NI_NAMEREQD as i32,
                    )
                }
                IpAddr::V6(v6) => {
                    let mut raw = SOCKADDR_IN6 {
                        sin6_family: AF_INET6,
                        ..Default::default()
                    };
                    raw.sin6_addr.u.Byte = v6.octets();
                    GetNameInfoW(
                        (&raw as *const SOCKADDR_IN6).cast::<SOCKADDR>(),
                        socklen_t(size_of::<SOCKADDR_IN6>() as i32),
                        Some(&mut name),
                        None,
                        NI_NAMEREQD as i32,
                    )
                }
            }
        };
        if code != 0 {
            return None;
        }
        let end = name.iter().position(|c| *c == 0).unwrap_or(name.len());
        let text = String::from_utf16_lossy(&name[..end]);
        // A router often answers with the address itself.
        (!text.is_empty() && text.parse::<IpAddr>().is_err()).then_some(text)
    }
}

#[cfg(test)]
mod tests {
    use std::net::IpAddr;

    use super::{Neighbour, group, maker, wanted};

    fn row(address: &str, mac: [u8; 6], interface: u32, online: bool) -> Neighbour {
        Neighbour {
            address: address.parse().unwrap(),
            mac,
            interface,
            online,
        }
    }

    #[test]
    fn only_devices_are_wanted() {
        let device = [0x00, 0x1b, 0x63, 1, 2, 3];
        let at = |a: &str| a.parse::<IpAddr>().unwrap();
        assert!(wanted(&at("192.0.2.10"), &device));
        assert!(!wanted(&at("224.0.0.251"), &[0x01, 0, 0x5e, 0, 0, 0xfb]));
        assert!(!wanted(&at("192.0.2.255"), &[0xff; 6]));
        assert!(!wanted(&at("192.0.2.11"), &[0; 6]));
        assert!(!wanted(&at("ff02::fb"), &device));
    }

    #[test]
    fn rows_become_devices_on_routed_networks() {
        let router = [0x00, 0x1b, 0x63, 0, 0, 1];
        let phone = [0x02 | 0x20, 0x11, 0x22, 0x33, 0x44, 0x55];
        let hidden = [0x00, 0x15, 0x5d, 0, 0, 9];
        let rows = [
            row("192.0.2.1", router, 7, true),
            row("fe80::1", router, 7, false),
            row("192.0.2.40", phone, 7, false),
            row("172.16.5.2", hidden, 30, true),
            row("192.0.2.255", [0xff; 6], 7, true),
        ];
        let routes = [(7, "192.0.2.1".parse().unwrap())];
        let devices = group(&rows, &routes);
        assert_eq!(devices.len(), 2);
        assert!(devices[0].router && devices[0].online && !devices[0].private_mac);
        assert_eq!(devices[0].addresses, ["192.0.2.1", "fe80::1"]);
        assert!(!devices[1].router && !devices[1].online && devices[1].private_mac);
        assert!(devices[1].maker.is_empty());
    }

    #[test]
    fn makers_come_from_the_registry() {
        assert!(maker(&[0x00, 0x1b, 0x63, 1, 2, 3]).is_some());
        assert_eq!(maker(&[0x02, 0x00, 0x00, 1, 2, 3]), None);
    }
}
