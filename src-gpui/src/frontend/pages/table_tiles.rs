//! The cards above the Services, Startup and Connections tables: four counts
//! each, as the Processes page has its overview band. The counts are pure
//! (`*_counts`), drawn with the Localhost page's tiles (`dash_tile`), and
//! left out in a window too short to spare their row.

use std::collections::HashSet;

use argus_core::connections::Connection;
use argus_core::services::ServiceInfo;
use argus_core::startup::StartupItem;

use super::*;

/// Below this window height the table keeps the room.
const SHORTEST: f32 = 600.;

#[derive(Debug, Default, PartialEq)]
struct ServiceCounts {
    total: usize,
    running: usize,
    stopped: usize,
    /// Set to start automatically, yet stopped: worth a look.
    stopped_automatic: usize,
    automatic: usize,
    delayed: usize,
    disabled: usize,
}

fn service_counts<'a>(services: impl IntoIterator<Item = &'a ServiceInfo>) -> ServiceCounts {
    let mut counts = ServiceCounts::default();
    for service in services {
        counts.total += 1;
        let start = service.start_type.unwrap_or("");
        let automatic = matches!(start, "auto" | "autoDelayed" | "boot" | "system");
        if service.state == "running" {
            counts.running += 1;
        } else if service.state == "stopped" {
            counts.stopped += 1;
            counts.stopped_automatic += usize::from(automatic);
        }
        counts.automatic += usize::from(automatic);
        counts.delayed += usize::from(start == "autoDelayed");
        counts.disabled += usize::from(start == "disabled");
    }
    counts
}

#[derive(Debug, Default, PartialEq)]
struct StartupCounts {
    total: usize,
    enabled: usize,
    tasks: usize,
    tasks_enabled: usize,
    publishers: usize,
    /// Without a publisher to name.
    unknown: usize,
}

fn startup_counts<'a>(items: impl IntoIterator<Item = &'a StartupItem>) -> StartupCounts {
    let mut counts = StartupCounts::default();
    let mut publishers = HashSet::new();
    for item in items {
        counts.total += 1;
        counts.enabled += usize::from(item.enabled);
        if item.location.ends_with("Task") {
            counts.tasks += 1;
            counts.tasks_enabled += usize::from(item.enabled);
        }
        match item.publisher.as_deref().map(str::trim) {
            Some(publisher) if !publisher.is_empty() => {
                publishers.insert(publisher.to_lowercase());
            }
            _ => counts.unknown += 1,
        }
    }
    counts.publishers = publishers.len();
    counts
}

#[derive(Debug, Default, PartialEq)]
struct ConnectionCounts {
    listening: usize,
    /// Listening on an address other machines can reach.
    open: usize,
    established: usize,
    remotes: usize,
    udp: usize,
    processes: usize,
}

/// Whether a local address answers only this machine.
fn loopback(address: &str) -> bool {
    address
        .parse::<std::net::IpAddr>()
        .is_ok_and(|ip| ip.is_loopback())
}

fn connection_counts<'a>(
    connections: impl IntoIterator<Item = &'a Connection>,
) -> ConnectionCounts {
    let mut counts = ConnectionCounts::default();
    let (mut remotes, mut processes) = (HashSet::new(), HashSet::new());
    for connection in connections {
        processes.insert(connection.pid);
        if connection.protocol == "udp" {
            counts.udp += 1;
        }
        match connection.state {
            Some("listen") => {
                counts.listening += 1;
                counts.open += usize::from(!loopback(&connection.local_address));
            }
            Some("established") => {
                counts.established += 1;
                if let Some(remote) = connection.remote_address.as_deref()
                    && !loopback(remote)
                {
                    remotes.insert(remote);
                }
            }
            _ => {}
        }
    }
    counts.remotes = remotes.len();
    counts.processes = processes.len();
    counts
}

impl Desktop {
    /// The row of cards above the page's table, or none for a page without
    /// them, before its list has come or in a short window.
    pub(super) fn table_tiles(&self, window: &Window) -> Option<AnyElement> {
        if window.viewport_size().height < px(SHORTEST) {
            return None;
        }
        let n = |count: usize| count.to_string();
        let tiles = match self.nav.page {
            Page::Services => {
                let list = self.net_lists.services.as_deref()?;
                let c = service_counts(list.iter().map(|s| s.as_ref()));
                [
                    (
                        label("services.tile.running"),
                        n(c.running),
                        tr!("services.tile.ofTotal", total = c.total),
                    ),
                    (
                        label("services.tile.stopped"),
                        n(c.stopped),
                        tr!(
                            "services.tile.stoppedAutomatic",
                            count = c.stopped_automatic
                        ),
                    ),
                    (
                        label("services.tile.automatic"),
                        n(c.automatic),
                        tr!("services.tile.delayed", count = c.delayed),
                    ),
                    (
                        label("services.tile.disabled"),
                        n(c.disabled),
                        label("services.tile.disabledNote"),
                    ),
                ]
            }
            Page::Startup => {
                let list = self.net_lists.startup.as_deref()?;
                let c = startup_counts(list.iter().map(|s| s.as_ref()));
                [
                    (
                        label("startup.tile.enabled"),
                        n(c.enabled),
                        tr!("startup.tile.ofTotal", total = c.total),
                    ),
                    (
                        label("startup.tile.disabled"),
                        n(c.total - c.enabled),
                        label("startup.tile.disabledNote"),
                    ),
                    (
                        label("startup.tile.tasks"),
                        n(c.tasks),
                        // "0 enabled" under a 0 would say nothing new.
                        if c.tasks == 0 {
                            label("startup.tile.tasksNote")
                        } else {
                            tr!("startup.tile.tasksEnabled", count = c.tasks_enabled)
                        },
                    ),
                    (
                        label("startup.tile.publishers"),
                        n(c.publishers),
                        if c.unknown == 0 {
                            label("startup.tile.allKnown")
                        } else {
                            tr!("startup.tile.unknown", count = c.unknown)
                        },
                    ),
                ]
            }
            Page::Network => {
                let list = self.net_lists.connections.as_deref()?;
                let c = connection_counts(list.iter().map(|s| s.as_ref()));
                [
                    (
                        label("connections.tile.listening"),
                        n(c.listening),
                        tr!("connections.tile.open", count = c.open),
                    ),
                    (
                        label("connections.tile.established"),
                        n(c.established),
                        tr!("connections.tile.remotes", count = c.remotes),
                    ),
                    (
                        label("connections.tile.udp"),
                        n(c.udp),
                        label("connections.tile.udpNote"),
                    ),
                    (
                        label("connections.tile.processes"),
                        n(c.processes),
                        label("connections.tile.processesNote"),
                    ),
                ]
            }
            _ => return None,
        };
        let mut row = div()
            .id("table-tiles")
            .flex_shrink_0()
            .mx(px(12.))
            .mb(px(10.))
            .flex()
            .gap(px(10.));
        for (name, figure, note) in tiles {
            row = row.child(
                self.dash_tile(name, figure, note, None)
                    .flex_1()
                    .flex_basis(px(0.)),
            );
        }
        Some(row.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::{connection_counts, loopback, service_counts, startup_counts};
    use argus_core::connections::Connection;
    use argus_core::services::ServiceInfo;
    use argus_core::startup::StartupItem;

    fn service(state: &'static str, start: &'static str) -> ServiceInfo {
        ServiceInfo {
            state,
            start_type: Some(start),
            ..ServiceInfo::default()
        }
    }

    #[test]
    fn services_count_by_state_and_start_type() {
        let list = [
            service("running", "auto"),
            service("stopped", "auto"),
            service("stopped", "autoDelayed"),
            service("stopped", "manual"),
            service("stopped", "disabled"),
            service("running", "manual"),
        ];
        let c = service_counts(&list);
        assert_eq!((c.total, c.running, c.stopped), (6, 2, 4));
        assert_eq!((c.stopped_automatic, c.automatic, c.delayed), (2, 3, 1));
        assert_eq!(c.disabled, 1);
    }

    fn item(location: &'static str, enabled: bool, publisher: Option<&str>) -> StartupItem {
        StartupItem {
            location,
            enabled,
            publisher: publisher.map(str::to_string),
            ..StartupItem::default()
        }
    }

    #[test]
    fn startup_counts_tasks_and_publishers_once_each() {
        let list = [
            item("hkcuRun", true, Some("Contoso Ltd.")),
            item("userTask", true, Some("contoso ltd.")),
            item("systemTask", false, Some("Fabrikam")),
            item("package", false, None),
            item("hklmRun", true, Some("  ")),
        ];
        let c = startup_counts(&list);
        assert_eq!((c.total, c.enabled), (5, 3));
        assert_eq!((c.tasks, c.tasks_enabled), (2, 1));
        assert_eq!((c.publishers, c.unknown), (2, 2));
    }

    fn connection(
        protocol: &'static str,
        state: Option<&'static str>,
        local: &str,
        remote: Option<&str>,
        pid: u32,
    ) -> Connection {
        Connection {
            protocol,
            state,
            local_address: local.into(),
            remote_address: remote.map(str::to_string),
            pid,
            ..Connection::default()
        }
    }

    #[test]
    fn connections_count_open_ports_remotes_and_processes() {
        let list = [
            connection("tcp", Some("listen"), "127.0.0.1", None, 10),
            connection("tcp", Some("listen"), "0.0.0.0", None, 10),
            connection("tcp", Some("listen"), "::", None, 11),
            connection(
                "tcp",
                Some("established"),
                "192.0.2.5",
                Some("198.51.100.7"),
                12,
            ),
            connection(
                "tcp",
                Some("established"),
                "192.0.2.5",
                Some("198.51.100.7"),
                12,
            ),
            connection("tcp", Some("established"), "::1", Some("::1"), 13),
            connection("udp", None, "0.0.0.0", None, 14),
        ];
        let c = connection_counts(&list);
        assert_eq!((c.listening, c.open), (3, 2));
        assert_eq!((c.established, c.remotes), (3, 1));
        assert_eq!((c.udp, c.processes), (1, 5));
        assert!(loopback("::1") && loopback("127.0.0.1") && !loopback("0.0.0.0"));
    }
}
