//! The Devices page's choices that need no window: what kind of device a
//! row looks like, the order of the list, and the figures over it.

/// What a device seems to be, from what the network tells about it. A
/// guess: only the router is known for sure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Router,
    Phone,
    Computer,
    Printer,
    Screen,
    Speaker,
    /// A device that plays what is cast to it: a Nest speaker, a Chromecast,
    /// an Echo or a Fire TV, which a maker alone does not tell apart.
    Cast,
    /// A box of the internet provider's: a gateway, an extender or a
    /// set-top box.
    Network,
    /// Anything else.
    Device,
}

/// What a maker's name says about the devices it makes on a home network,
/// for a device that tells nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// Google's Nest speakers and displays and its Chromecasts.
    GoogleCast,
    /// Amazon's Echo speakers and Fire TVs.
    Amazon,
    Roku,
    Sonos,
    /// Makers of providers' gateways, extenders and set-top boxes.
    NetworkBox,
}

impl Family {
    pub fn of(maker: &str) -> Option<Family> {
        let maker = maker.to_lowercase();
        let made = |words: &[&str]| words.iter().any(|w| maker.contains(w));
        if made(&["google"]) {
            Some(Family::GoogleCast)
        } else if made(&["amazon"]) {
            Some(Family::Amazon)
        } else if made(&["roku"]) {
            Some(Family::Roku)
        } else if made(&["sonos"]) {
            Some(Family::Sonos)
        } else if made(&[
            "sercomm",
            "arris",
            "technicolor",
            "sagemcom",
            "askey",
            "actiontec",
            "commscope",
        ]) {
            Some(Family::NetworkBox)
        } else {
            None
        }
    }

    pub const fn kind(self) -> Kind {
        match self {
            Family::GoogleCast | Family::Amazon => Kind::Cast,
            Family::Roku => Kind::Screen,
            Family::Sonos => Kind::Speaker,
            Family::NetworkBox => Kind::Network,
        }
    }
}

impl Kind {
    /// The kind of a device, from whether it is the router, whether its
    /// hardware address is made up, its name and maker, and, with discovery,
    /// its model and what it says it is (`told`, a `discovery::Told` word).
    pub fn guess(
        router: bool,
        private_mac: bool,
        name: &str,
        maker: &str,
        model: &str,
        told: &str,
    ) -> Kind {
        if router {
            return Kind::Router;
        }
        match told {
            "router" => return Kind::Router,
            "screen" => return Kind::Screen,
            "speaker" => return Kind::Speaker,
            "printer" => return Kind::Printer,
            "phone" => return Kind::Phone,
            "computer" => return Kind::Computer,
            _ => {}
        }
        let name = format!("{name} {model}").to_lowercase();
        let maker = maker.to_lowercase();
        let named = |words: &[&str]| words.iter().any(|w| name.contains(w));
        let made = |words: &[&str]| words.iter().any(|w| maker.contains(w));
        if named(&["printer", "laserjet", "officejet", "deskjet"])
            || made(&[
                "epson", "canon", "brother", "hewlett", "xerox", "kyocera", "lexmark",
            ])
        {
            Kind::Printer
        } else if named(&["iphone", "ipad", "android", "pixel", "galaxy", "phone"]) {
            Kind::Phone
        } else if named(&["tv", "roku", "chromecast", "firetv", "shield"]) || made(&["roku"]) {
            Kind::Screen
        } else if named(&[
            "speaker",
            "sonos",
            "homepod",
            "nest audio",
            "nest mini",
            "echo",
        ]) {
            Kind::Speaker
        } else if named(&[
            "laptop",
            "desktop",
            "macbook",
            "imac",
            "-pc",
            "pc-",
            "workstation",
        ]) {
            Kind::Computer
        } else if let Some(family) = Family::of(&maker) {
            family.kind()
        } else if private_mac {
            // Phones, tablets and laptops make up an address per network;
            // phones are the most of them.
            Kind::Phone
        } else {
            Kind::Device
        }
    }

    /// The icon the page draws for it.
    pub const fn icon(self) -> &'static str {
        match self {
            Kind::Router => "RouterIcon",
            Kind::Phone => "SmartphoneIcon",
            Kind::Computer => "LaptopIcon",
            Kind::Printer => "PrinterIcon",
            Kind::Screen => "TvIcon",
            Kind::Speaker => "SpeakerIcon",
            Kind::Cast => "CastIcon",
            Kind::Network => "NetworkIcon",
            Kind::Device => "ComputerIcon",
        }
    }
}

/// The list's own order: the router, then the devices heard from lately,
/// then by address (IPv4 by its number, before IPv6).
pub fn order_key(router: bool, online: bool, address: &str) -> (bool, bool, u8, u128, String) {
    let (family, number) = match address.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(v4)) => (0, u128::from(u32::from(v4))),
        Ok(std::net::IpAddr::V6(v6)) => (1, u128::from(v6)),
        Err(_) => (2, 0),
    };
    (!router, !online, family, number, address.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{Family, Kind, order_key};

    #[test]
    fn kinds_follow_what_the_network_tells() {
        assert_eq!(Kind::guess(true, false, "", "", "", ""), Kind::Router);
        assert_eq!(
            Kind::guess(false, false, "", "Brother Industries", "", ""),
            Kind::Printer
        );
        assert_eq!(
            Kind::guess(false, true, "Contoso-iPhone", "", "", ""),
            Kind::Phone
        );
        assert_eq!(Kind::guess(false, true, "", "", "", ""), Kind::Phone);
        assert_eq!(
            Kind::guess(false, false, "living-room-tv", "", "", ""),
            Kind::Screen
        );
        assert_eq!(
            Kind::guess(false, false, "fabrikam-laptop", "", "", ""),
            Kind::Computer
        );
        assert_eq!(
            Kind::guess(false, false, "", "Contoso", "", ""),
            Kind::Device
        );
    }

    #[test]
    fn makers_tell_a_family_when_nothing_else_does() {
        assert_eq!(Family::of("Google"), Some(Family::GoogleCast));
        assert_eq!(Family::of("Amazon Technologies"), Some(Family::Amazon));
        assert_eq!(Family::of("Sercomm Philippines"), Some(Family::NetworkBox));
        assert_eq!(Family::of("Contoso"), None);
        assert_eq!(Kind::guess(false, false, "", "Google", "", ""), Kind::Cast);
        assert_eq!(
            Kind::guess(false, false, "", "Sercomm", "", ""),
            Kind::Network
        );
        // What it says, or its name, still comes first.
        assert_eq!(
            Kind::guess(false, false, "", "Google", "", "speaker"),
            Kind::Speaker
        );
        assert_eq!(
            Kind::guess(false, false, "office-pixel", "Google", "", ""),
            Kind::Phone
        );
    }

    #[test]
    fn what_a_device_says_comes_first() {
        assert_eq!(Kind::guess(false, true, "", "", "", "screen"), Kind::Screen);
        assert_eq!(
            Kind::guess(false, false, "", "Contoso", "", "router"),
            Kind::Router
        );
        assert_eq!(
            Kind::guess(false, false, "Kitchen", "Contoso", "Contoso Speaker", ""),
            Kind::Speaker
        );
    }

    #[test]
    fn the_router_comes_first_then_who_is_online_then_addresses() {
        let mut rows = [
            (false, false, "192.0.2.5"),
            (false, true, "192.0.2.30"),
            (false, true, "192.0.2.4"),
            (true, true, "192.0.2.1"),
            (false, true, "fe80::1"),
        ];
        rows.sort_by_key(|(router, online, address)| order_key(*router, *online, address));
        let addresses: Vec<&str> = rows.iter().map(|r| r.2).collect();
        assert_eq!(
            addresses,
            [
                "192.0.2.1",
                "192.0.2.4",
                "192.0.2.30",
                "fe80::1",
                "192.0.2.5"
            ]
        );
    }
}
