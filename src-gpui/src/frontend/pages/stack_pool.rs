//! The Localhost page's server list, with PHP's workers as one entry: the
//! supervisor runs a pool of `php-cgi` processes named `php-1`, `php-2`…
//! (`php-8.3-1`… for a pool a site asked for), which say the same thing
//! six times over. A pool's card shows how many processes it has, their
//! ports, one state for all of them, and their figures added up. The server
//! of the local models is part of the AI router and has no card of its own.

use crate::commands::DevServer;

/// One card of the server list: a server, or a pool of numbered workers.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::frontend) struct Unit {
    /// A server as it is, or the pool as one: named after the pool, its
    /// state the one that matters most, its restarts added up.
    pub server: DevServer,
    /// The processes the figures add up: those that run.
    pub pids: Vec<u32>,
    /// How many workers the pool has; 1 for a server.
    pub count: usize,
    /// The pool's last port, when its workers have more than one.
    pub last_port: Option<u16>,
}

/// The pool a numbered worker belongs to: `php-1` is in `php`, `php-8.3-2`
/// in `php-8.3`; `php-8.4` and `apache` are in none.
pub(super) fn pool_of(name: &str) -> Option<&str> {
    let (pool, number) = name.rsplit_once('-')?;
    (pool.starts_with("php") && !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
        .then_some(pool)
}

/// The state that says the most about a pool: a failure first, then
/// anything under way, then running, then stopped.
fn pool_state<'a>(members: &[&'a DevServer]) -> &'a str {
    const ORDER: [&str; 6] = [
        "failed",
        "restarting",
        "starting",
        "stopping",
        "running",
        "stopped",
    ];
    ORDER
        .iter()
        .find_map(|state| {
            members
                .iter()
                .find(|m| m.state == *state)
                .map(|m| m.state.as_str())
        })
        .unwrap_or_else(|| members.first().map_or("stopped", |m| m.state.as_str()))
}

fn running_pid(server: &DevServer) -> Option<u32> {
    server.pid.filter(|_| server.state == "running")
}

/// The server list as cards, in the order the supervisor lists them; a
/// pool takes the place of its first worker.
pub(in crate::frontend) fn units(servers: &[DevServer]) -> Vec<Unit> {
    let mut order: Vec<(String, Vec<&DevServer>)> = Vec::new();
    for server in servers {
        let key = pool_of(&server.name).unwrap_or(&server.name);
        match order.iter_mut().find(|(k, _)| k == key) {
            Some((_, members)) if pool_of(&server.name).is_some() => members.push(server),
            _ => order.push((key.to_owned(), vec![server])),
        }
    }
    let units = order
        .into_iter()
        .map(|(key, members)| {
            if members.len() == 1 && pool_of(&members[0].name).is_none() {
                let server = members[0].clone();
                return Unit {
                    pids: running_pid(&server).into_iter().collect(),
                    server,
                    count: 1,
                    last_port: None,
                };
            }
            let state = pool_state(&members).to_owned();
            let ports: Vec<u16> = members.iter().filter_map(|m| m.port).collect();
            let (first, last) = (ports.iter().min().copied(), ports.iter().max().copied());
            Unit {
                server: DevServer {
                    name: key,
                    reason: members
                        .iter()
                        .find(|m| m.state == state)
                        .and_then(|m| m.reason.clone()),
                    state,
                    pid: None,
                    port: first,
                    restarts: members.iter().map(|m| m.restarts).sum(),
                },
                pids: members.iter().filter_map(|m| running_pid(m)).collect(),
                count: members.len(),
                last_port: last.filter(|&last| Some(last) != first),
            }
        })
        .collect();
    with_local_models(units)
}

/// The router's card with the local models' server in it: its processes are
/// added, and a failure of it shows there. Without a router it stays.
fn with_local_models(mut units: Vec<Unit>) -> Vec<Unit> {
    use haskone_core::{freellmapi, llamacpp};
    let at = |units: &[Unit], name| units.iter().position(|u| u.server.name == name);
    if at(&units, freellmapi::PROGRAM).is_none() {
        return units;
    }
    let Some(local) = at(&units, llamacpp::PROGRAM) else {
        return units;
    };
    let local = units.remove(local);
    if let Some(at) = at(&units, freellmapi::PROGRAM) {
        let router = &mut units[at];
        router.pids.extend(local.pids);
        router.server.restarts += local.server.restarts;
        if router.server.state == "running" && local.server.state != "stopped" {
            let state = pool_state(&[&router.server, &local.server]).to_owned();
            if state != router.server.state {
                router.server.state = state;
                router.server.reason = local.server.reason;
            }
        }
    }
    units
}

#[cfg(test)]
mod tests {
    use super::{pool_of, units};
    use crate::commands::DevServer;

    fn server(name: &str, state: &str, pid: Option<u32>, port: Option<u16>) -> DevServer {
        DevServer {
            name: name.into(),
            state: state.into(),
            pid,
            port,
            ..DevServer::default()
        }
    }

    #[test]
    fn numbered_php_workers_belong_to_a_pool() {
        assert_eq!(pool_of("php-1"), Some("php"));
        assert_eq!(pool_of("php-8.3-12"), Some("php-8.3"));
        assert_eq!(pool_of("php-8.4"), None);
        assert_eq!(pool_of("apache"), None);
        assert_eq!(pool_of("worker-2"), None);
        assert_eq!(pool_of("php-"), None);
    }

    #[test]
    fn the_local_models_are_part_of_the_router() {
        let router = server("ai", "running", Some(1), Some(31415));
        let list = [
            server("llamacpp", "running", Some(2), Some(31417)),
            router.clone(),
        ];
        let both = units(&list);
        assert_eq!(both.len(), 1);
        assert_eq!(both[0].pids, [1, 2]);
        assert_eq!(both[0].server, router);
        let mut failed = server("llamacpp", "failed", None, Some(31417));
        failed.reason = Some("exited".into());
        let shown = units(&[router.clone(), failed.clone()]);
        assert_eq!(shown[0].server.state, "failed");
        assert_eq!(shown[0].server.reason.as_deref(), Some("exited"));
        // Not in use, it changes nothing; alone, it has its own card.
        let idle = units(&[router, server("llamacpp", "stopped", None, None)]);
        assert_eq!(idle[0].server.state, "running");
        assert_eq!(units(&[failed])[0].server.name, "llamacpp");
    }

    #[test]
    fn a_pool_is_one_card_with_its_ports_state_and_running_processes() {
        let mut failed = server("php-3", "failed", None, Some(9102));
        failed.reason = Some("exited".into());
        failed.restarts = 2;
        let list = [
            server("php-1", "running", Some(10), Some(9100)),
            server("database", "running", Some(20), Some(3306)),
            server("php-2", "running", Some(11), Some(9101)),
            failed,
            server("php-8.3-1", "stopped", None, Some(9200)),
            server("apache", "stopped", Some(30), Some(80)),
        ];
        let units = units(&list);
        let names: Vec<&str> = units.iter().map(|u| u.server.name.as_str()).collect();
        assert_eq!(names, ["php", "database", "php-8.3", "apache"]);
        let php = &units[0];
        assert_eq!(php.count, 3);
        assert_eq!(php.server.state, "failed", "a failed worker shows");
        assert_eq!(php.server.reason.as_deref(), Some("exited"));
        assert_eq!(php.server.restarts, 2);
        assert_eq!((php.server.port, php.last_port), (Some(9100), Some(9102)));
        assert_eq!(php.pids, [10, 11]);
        assert_eq!(units[2].count, 1);
        assert_eq!(units[2].last_port, None);
        assert!(units[3].pids.is_empty(), "a stopped server counts nothing");
        assert_eq!(units[1].pids, [20]);
    }
}
