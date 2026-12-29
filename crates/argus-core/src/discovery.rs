//! What devices on the local network say about themselves when asked: the
//! names their owners gave them, their models and makers. Windows asks for
//! us (DNS-SD over multicast DNS, and UPnP), the same way File Explorer's
//! Network view does, so haskone opens no socket of its own. Asking sends
//! short discovery messages to the local network; the Devices page does it
//! only while its switch is on. Each kind of query waits about 30 seconds
//! for answers, so `ask` is for a background thread.

use std::net::{IpAddr, Ipv6Addr};

/// One device's answer to one kind of question.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Announced {
    /// The addresses it answered from or gave, IPv4 and IPv6.
    pub addresses: Vec<IpAddr>,
    /// The id Windows gives the physical device: answers to different
    /// questions from the same device share it.
    pub group: String,
    /// The name its owner gave it, such as "Living Room speaker".
    pub name: String,
    /// Its model, such as "Nest Audio".
    pub model: String,
    /// Who made it, as it says.
    pub maker: String,
    /// What it is, when its answer tells: one of the `Told` words.
    pub told: Told,
    /// What it offers, by the service it answered for (`Service::offer`).
    pub offers: Vec<&'static str>,
}

/// What a device's answer says it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Told {
    #[default]
    Unknown,
    Router,
    Screen,
    Speaker,
    Printer,
    Phone,
    Computer,
}

impl Told {
    /// The word kept in `NetDevice::told`.
    pub const fn word(self) -> &'static str {
        match self {
            Told::Unknown => "",
            Told::Router => "router",
            Told::Screen => "screen",
            Told::Speaker => "speaker",
            Told::Printer => "printer",
            Told::Phone => "phone",
            Told::Computer => "computer",
        }
    }
}

/// A DNS-SD service type and how to read its answers.
#[derive(Clone, Copy)]
enum Service {
    /// Google Cast: TVs, Chromecasts and Nest speakers and displays.
    Cast,
    /// AirPlay receivers: Apple TVs, many smart TVs and speakers.
    AirPlay,
    /// Apple phones, tablets and computers.
    Companion,
    /// Apple computers' own model.
    DeviceInfo,
    /// Network printers.
    Printer,
    /// Amazon Fire TV.
    FireTv,
    /// Android and Google TV.
    AndroidTv,
}

impl Service {
    /// What a device answering for it offers, as `NetDevice::offers` keeps
    /// it; empty for the services that only describe a device.
    const fn offer(self) -> &'static str {
        match self {
            Service::Cast => "cast",
            Service::AirPlay => "airplay",
            Service::Printer => "print",
            Service::FireTv => "firetv",
            Service::AndroidTv => "androidtv",
            Service::Companion | Service::DeviceInfo => "",
        }
    }
}

const SERVICES: [(Service, &str); 7] = [
    (Service::Cast, "_googlecast._tcp"),
    (Service::AirPlay, "_airplay._tcp"),
    (Service::Companion, "_companion-link._tcp"),
    (Service::DeviceInfo, "_device-info._tcp"),
    (Service::Printer, "_ipp._tcp"),
    (Service::FireTv, "_amzn-wplay._tcp"),
    (Service::AndroidTv, "_androidtvremote2._tcp"),
];

/// The value of `key` in DNS-SD text attributes (`key=value` each).
fn attribute<'a>(attributes: &'a [String], key: &str) -> Option<&'a str> {
    attributes.iter().find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k.eq_ignore_ascii_case(key) && !v.trim().is_empty()).then(|| v.trim())
    })
}

/// What a DNS-SD answer says, from its service, instance name and text
/// attributes: (name, model, maker, told).
fn read_service(
    service: Service,
    instance: &str,
    attributes: &[String],
) -> (String, String, String, Told) {
    let own = |s: Option<&str>| s.unwrap_or_default().to_owned();
    match service {
        Service::Cast => {
            let model = own(attribute(attributes, "md"));
            let told = cast_kind(&model);
            (own(attribute(attributes, "fn")), model, String::new(), told)
        }
        Service::AirPlay => (
            instance.to_owned(),
            own(attribute(attributes, "model")),
            own(attribute(attributes, "manufacturer")),
            Told::Unknown,
        ),
        Service::Companion => {
            let model = own(attribute(attributes, "rpMd"));
            let told = apple_kind(&model);
            (instance.to_owned(), model, "Apple".to_owned(), told)
        }
        Service::DeviceInfo => {
            let model = own(attribute(attributes, "model"));
            let told = apple_kind(&model);
            (instance.to_owned(), model, String::new(), told)
        }
        Service::Printer => (
            instance.to_owned(),
            own(attribute(attributes, "ty")),
            own(attribute(attributes, "usb_MFG")),
            Told::Printer,
        ),
        Service::FireTv => (
            instance.to_owned(),
            "Fire TV".to_owned(),
            "Amazon".to_owned(),
            Told::Screen,
        ),
        Service::AndroidTv => (
            instance.to_owned(),
            String::new(),
            String::new(),
            Told::Screen,
        ),
    }
}

/// A Google Cast model's kind: speakers have no screen.
fn cast_kind(model: &str) -> Told {
    let model = model.to_lowercase();
    if ["audio", "mini", "home", "speaker", "max"]
        .iter()
        .any(|w| model.contains(w))
        && !model.contains("hub")
    {
        Told::Speaker
    } else {
        Told::Screen
    }
}

/// An Apple model id's kind (`iPhone14,2`, `MacBookPro18,1`, `AppleTV11,1`).
fn apple_kind(model: &str) -> Told {
    let model = model.to_lowercase();
    if model.starts_with("iphone") || model.starts_with("ipad") || model.starts_with("ipod") {
        Told::Phone
    } else if model.starts_with("appletv") {
        Told::Screen
    } else if model.starts_with("audioaccessory") {
        Told::Speaker
    } else if model.starts_with("mac") || model.starts_with("imac") {
        Told::Computer
    } else {
        Told::Unknown
    }
}

/// A UPnP device's kind, from the category Windows gives it.
fn upnp_kind(category: &str) -> Told {
    let category = category.to_lowercase();
    if category.starts_with("network") {
        Told::Router
    } else if category.starts_with("printfax") || category.starts_with("printer") {
        Told::Printer
    } else if category.starts_with("multimedia") || category.starts_with("display") {
        Told::Screen
    } else if category.starts_with("computer") {
        Told::Computer
    } else {
        Told::Unknown
    }
}

/// The hardware address an IPv6 address was made from, when it was made
/// the old way (EUI-64: the address's last half is the hardware address
/// with `ff:fe` in the middle and one bit flipped).
pub fn eui64_mac(address: &Ipv6Addr) -> Option<String> {
    let b = address.octets();
    if b[11] != 0xff || b[12] != 0xfe {
        return None;
    }
    let mac = [b[8] ^ 0x02, b[9], b[10], b[13], b[14], b[15]];
    Some(
        mac.iter()
            .map(|x| format!("{x:02x}"))
            .collect::<Vec<_>>()
            .join(":"),
    )
}

/// The answers that are about the device with hardware address `mac` and
/// these addresses: those from one of its addresses or made from its
/// hardware address, and any other answer from the same physical device.
pub fn about<'a>(
    announced: &'a [Announced],
    mac: &str,
    addresses: &[String],
) -> Vec<&'a Announced> {
    let mine = |a: &Announced| {
        a.addresses.iter().any(|ip| {
            addresses
                .iter()
                .any(|own| own.parse::<IpAddr>().is_ok_and(|own| own == *ip))
                || matches!(ip, IpAddr::V6(v6) if eui64_mac(v6).as_deref() == Some(mac))
        })
    };
    let groups: Vec<&str> = announced
        .iter()
        .filter(|a| mine(a))
        .map(|a| a.group.as_str())
        .filter(|g| !g.is_empty())
        .collect();
    announced
        .iter()
        .filter(|a| mine(a) || groups.contains(&a.group.as_str()))
        .collect()
}

/// What the answers about one device add up to: the first name, model and
/// maker any of them gives (with runs of spaces made one), and the first
/// kind told.
pub fn sum(answers: &[&Announced]) -> Announced {
    let first = |f: fn(&Announced) -> &str| {
        answers
            .iter()
            .map(|a| f(a))
            .find(|s| !s.trim().is_empty())
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    Announced {
        addresses: Vec::new(),
        group: String::new(),
        name: first(|a| &a.name),
        model: first(|a| &a.model),
        maker: first(|a| &a.maker),
        told: answers
            .iter()
            .map(|a| a.told)
            .find(|t| *t != Told::Unknown)
            .unwrap_or_default(),
        offers: {
            let mut offers: Vec<&'static str> = answers
                .iter()
                .flat_map(|a| a.offers.iter().copied())
                .collect();
            offers.sort_unstable();
            offers.dedup();
            offers
        },
    }
}

/// Asks the local network what is on it, through Windows. Blocks for about
/// 30 seconds; empty where Windows cannot ask.
#[cfg(windows)]
pub fn ask() -> Vec<Announced> {
    use std::sync::Once;
    static MTA: Once = Once::new();
    // Keeps a multithreaded apartment for the WinRT calls on these threads.
    MTA.call_once(|| unsafe {
        let _ = windows::Win32::System::Com::CoIncrementMTAUsage();
    });
    std::thread::scope(|scope| {
        let services: Vec<_> = SERVICES
            .iter()
            .map(|&(service, name)| scope.spawn(move || winrt::services(service, name)))
            .collect();
        let upnp = scope.spawn(winrt::upnp);
        let mut all: Vec<Announced> = services
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_default())
            .collect();
        all.extend(upnp.join().unwrap_or_default());
        all
    })
}

#[cfg(not(windows))]
pub fn ask() -> Vec<Announced> {
    Vec::new()
}

#[cfg(windows)]
mod winrt {
    use super::{Announced, Service, read_service, upnp_kind};
    use std::net::IpAddr;
    use windows::Devices::Enumeration::{DeviceInformation, DeviceInformationKind};
    use windows::Foundation::Collections::{IIterable, IMapView};
    use windows::Foundation::{IPropertyValue, PropertyType};
    use windows::core::{Array, HSTRING, IInspectable, Interface};

    const DNSSD: &str = "{4526e8c1-8aac-4153-9b16-55e86ada0e54}";
    const UPNP: &str = "{0e261de4-12f0-46e6-91ba-428607ccef64}";

    /// A property as Windows boxes it.
    fn value(properties: &IMapView<HSTRING, IInspectable>, key: &str) -> Option<IPropertyValue> {
        properties
            .Lookup(&HSTRING::from(key))
            .ok()?
            .cast::<IPropertyValue>()
            .ok()
    }

    /// A property's text, or the texts of a list of them; a GUID (as
    /// container ids are) in lowercase without braces.
    fn texts(properties: &IMapView<HSTRING, IInspectable>, key: &str) -> Vec<String> {
        let Some(value) = value(properties, key) else {
            return Vec::new();
        };
        match value.Type() {
            Ok(PropertyType::Guid) => value
                .GetGuid()
                .map(|g| vec![format!("{g:?}").trim_matches(['{', '}']).to_lowercase()])
                .unwrap_or_default(),
            Ok(PropertyType::String) => value
                .GetString()
                .map(|s| vec![s.to_string_lossy()])
                .unwrap_or_default(),
            Ok(PropertyType::StringArray) => {
                let mut list = Array::<HSTRING>::new();
                if value.GetStringArray(&mut list).is_err() {
                    return Vec::new();
                }
                list.iter().map(|s| s.to_string_lossy()).collect()
            }
            _ => Vec::new(),
        }
    }

    fn text(properties: &IMapView<HSTRING, IInspectable>, key: &str) -> String {
        texts(properties, key)
            .into_iter()
            .next()
            .unwrap_or_default()
    }

    fn addresses(properties: &IMapView<HSTRING, IInspectable>) -> Vec<IpAddr> {
        texts(properties, "System.Devices.IpAddress")
            .iter()
            .filter_map(|a| a.parse().ok())
            .collect()
    }

    fn find(filter: &str, keys: &[&str], kind: DeviceInformationKind) -> Vec<DeviceInformation> {
        let keys: Vec<HSTRING> = keys.iter().map(|k| HSTRING::from(*k)).collect();
        let Ok(found) = DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(
            &HSTRING::from(filter),
            &IIterable::from(keys),
            kind,
        )
        .and_then(|op| op.join()) else {
            return Vec::new();
        };
        found.into_iter().collect()
    }

    pub(super) fn services(service: Service, name: &str) -> Vec<Announced> {
        let filter = format!(
            "System.Devices.AepService.ProtocolId:=\"{DNSSD}\" AND System.Devices.Dnssd.Domain:=\"local\" AND System.Devices.Dnssd.ServiceName:=\"{name}\""
        );
        let keys = [
            "System.Devices.Dnssd.InstanceName",
            "System.Devices.Dnssd.TextAttributes",
            "System.Devices.IpAddress",
            "System.Devices.AepService.ContainerId",
        ];
        find(
            &filter,
            &keys,
            DeviceInformationKind::AssociationEndpointService,
        )
        .iter()
        .filter_map(|device| {
            let properties = device.Properties().ok()?;
            let instance = text(&properties, "System.Devices.Dnssd.InstanceName");
            let attributes = texts(&properties, "System.Devices.Dnssd.TextAttributes");
            let (name, model, maker, told) = read_service(service, &instance, &attributes);
            Some(Announced {
                addresses: addresses(&properties),
                group: text(&properties, "System.Devices.AepService.ContainerId").to_lowercase(),
                name,
                model,
                maker,
                told,
                offers: [service.offer()]
                    .into_iter()
                    .filter(|o| !o.is_empty())
                    .collect(),
            })
        })
        .collect()
    }

    pub(super) fn upnp() -> Vec<Announced> {
        let filter = format!("System.Devices.Aep.ProtocolId:=\"{UPNP}\"");
        let keys = [
            "System.Devices.Aep.Manufacturer",
            "System.Devices.Aep.ModelName",
            "System.Devices.Aep.Category",
            "System.Devices.IpAddress",
            "System.Devices.Aep.ContainerId",
            "System.Devices.Aep.IsPresent",
        ];
        find(&filter, &keys, DeviceInformationKind::AssociationEndpoint)
            .iter()
            .filter_map(|device| {
                let properties = device.Properties().ok()?;
                // Windows remembers devices it once saw; only those here now count.
                let present = value(&properties, "System.Devices.Aep.IsPresent")
                    .and_then(|v| v.GetBoolean().ok());
                if present != Some(true) {
                    return None;
                }
                Some(Announced {
                    addresses: addresses(&properties),
                    group: text(&properties, "System.Devices.Aep.ContainerId").to_lowercase(),
                    name: device
                        .Name()
                        .map(|n| n.to_string_lossy())
                        .unwrap_or_default(),
                    model: text(&properties, "System.Devices.Aep.ModelName"),
                    maker: text(&properties, "System.Devices.Aep.Manufacturer"),
                    told: upnp_kind(&text(&properties, "System.Devices.Aep.Category")),
                    offers: Vec::new(),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Announced, Service, Told, about, apple_kind, cast_kind, eui64_mac, read_service, sum,
        upnp_kind,
    };
    use std::net::IpAddr;

    fn said(addresses: &[&str], group: &str, name: &str, model: &str, told: Told) -> Announced {
        Announced {
            addresses: addresses
                .iter()
                .map(|a| a.parse::<IpAddr>().unwrap())
                .collect(),
            group: group.into(),
            name: name.into(),
            model: model.into(),
            maker: String::new(),
            told,
            offers: Vec::new(),
        }
    }

    #[test]
    fn cast_answers_give_the_owners_name_and_model() {
        let attributes: Vec<String> = ["id=0123", "md=Nest Audio", "fn=Kitchen speaker", "rm"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let (name, model, _, told) = read_service(Service::Cast, "Nest-Audio-0123", &attributes);
        assert_eq!(
            (name.as_str(), model.as_str(), told),
            ("Kitchen speaker", "Nest Audio", Told::Speaker)
        );
        assert_eq!(cast_kind("Chromecast Ultra"), Told::Screen);
        assert_eq!(cast_kind("Google Nest Hub"), Told::Screen);
    }

    #[test]
    fn kinds_come_from_models_and_categories() {
        assert_eq!(apple_kind("iPhone14,2"), Told::Phone);
        assert_eq!(apple_kind("MacBookPro18,1"), Told::Computer);
        assert_eq!(apple_kind("AppleTV11,1"), Told::Screen);
        assert_eq!(upnp_kind("Network"), Told::Router);
        assert_eq!(
            upnp_kind("Multimedia.ApplicationLauncher.DIAL"),
            Told::Screen
        );
        assert_eq!(upnp_kind("Other"), Told::Unknown);
    }

    #[test]
    fn hardware_addresses_come_back_from_old_style_ipv6() {
        let v6 = "2001:db8::0200:5eff:fe00:5301".parse().unwrap();
        assert_eq!(eui64_mac(&v6).as_deref(), Some("00:00:5e:00:53:01"));
        let private = "2001:db8::b834:3395:297:5ded".parse().unwrap();
        assert_eq!(eui64_mac(&private), None);
    }

    #[test]
    fn answers_join_by_address_hardware_address_and_device() {
        let announced = vec![
            // Answers from an IPv6 address made from the hardware address.
            said(
                &["2001:db8::0200:5eff:fe00:5301"],
                "a",
                "Kitchen speaker",
                "Nest Audio",
                Told::Speaker,
            ),
            // A private IPv6 address, but the same device as a UPnP answer.
            said(&["2001:db8::1:2:3:4"], "b", "Den TV", "", Told::Screen),
            said(&["192.0.2.57"], "b", "", "Contoso 4K", Told::Unknown),
            said(&["192.0.2.99"], "c", "Elsewhere", "", Told::Unknown),
        ];
        let mut spaced = said(&["192.0.2.8"], "", "Contoso   Den", "", Told::Unknown);
        spaced.maker = " Contoso ".into();
        let tidy = sum(&[&spaced]);
        assert_eq!(
            (tidy.name.as_str(), tidy.maker.as_str()),
            ("Contoso Den", "Contoso")
        );
        let speaker = about(&announced, "00:00:5e:00:53:01", &["192.0.2.24".into()]);
        assert_eq!(sum(&speaker).name, "Kitchen speaker");
        let tv = sum(&about(
            &announced,
            "02:00:5e:00:53:02",
            &["192.0.2.57".into()],
        ));
        assert_eq!(
            (tv.name.as_str(), tv.model.as_str(), tv.told),
            ("Den TV", "Contoso 4K", Told::Screen)
        );
        assert!(about(&announced, "02:00:5e:00:53:03", &["192.0.2.5".into()]).is_empty());
    }
}
