//! The local web server as AI clients are told of it
//! (`argus_app::automation::local_server`), from what the Localhost page
//! shows.

use std::sync::LazyLock;

use argus_app::automation::local_server::{
    LocalIssue, LocalLogs, LocalProgram, LocalProject, LocalServer,
};
use argus_app::automation::log_look::{LogLook, LogReader};
use haskone_core::stack::has_config;

use crate::commands::{self, DevStackView};
use crate::native_runtime::Host;

pub(crate) fn read(host: &Host, check: bool) -> Result<LocalServer, String> {
    // The reason may name a folder: the log and the page have it.
    commands::dev_stack(host, check)
        .map(told)
        .map_err(|_| "The local server's folder could not be read.".to_owned())
}

pub(crate) fn logs(host: &Host) -> Option<LocalLogs> {
    let root = crate::dev_cli::root(host).ok()?;
    has_config(&root).then(|| LocalLogs {
        folder: root.join("logs"),
        noise: haskone_core::landing::PATH,
    })
}

/// What the Localhost page's log panel shows, of `program` or of all.
pub(crate) fn log_look(host: &Host, program: &str, wrong: bool) -> LogLook {
    static READER: LazyLock<LogReader> = LazyLock::new(LogReader::default);
    /// As many as the panel lays out.
    const MOST: usize = 150;
    logs(host).map_or_else(LogLook::default, |logs| {
        let folders = crate::automation::user_folders();
        READER.look(&logs, &folders, program, wrong, MOST)
    })
}

fn told(view: DevStackView) -> LocalServer {
    let some = |text: &str| (!text.is_empty()).then(|| text.to_owned());
    LocalServer {
        set_up: view.set_up,
        state: match (view.stopping, view.starting, view.running) {
            (true, _, _) => "stopping",
            (_, true, _) => "starting",
            (_, _, true) => "running",
            _ => "stopped",
        },
        servers: view
            .servers
            .iter()
            .map(|server| LocalProgram {
                name: server.name.clone(),
                software: view.software_of(&server.name).map(|(name, version)| {
                    if version.is_empty() {
                        name
                    } else {
                        format!("{name} {version}")
                    }
                }),
                state: server.state.clone(),
                reason: server.reason.clone(),
                port: server.port,
                pid: server.pid,
                restarts: server.restarts,
            })
            .collect(),
        projects: view
            .sites
            .iter()
            .map(|site| LocalProject {
                name: site.name.clone(),
                address: site.address.clone(),
                folder: site.folder.clone(),
                framework: some(&site.framework),
                php: some(&site.php),
                app_port: (site.app_port != 0).then_some(site.app_port),
            })
            .collect(),
        requests: view
            .figures
            .as_ref()
            .map(|f| (f.hours.iter().sum(), f.failed)),
        database_bytes: view.figures.as_ref().and_then(|f| f.database),
        issues: view.findings.map(|found| {
            found
                .into_iter()
                .map(|finding| LocalIssue {
                    summary: finding.summary,
                    details: finding.details,
                    fixes: finding.actions.into_iter().map(|a| a.text).collect(),
                })
                .collect()
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::told;
    use crate::commands::{DevServer, DevService, DevStackView, DevVersion};

    #[test]
    fn servers_are_told_with_their_software_and_version() {
        let view = DevStackView {
            set_up: true,
            running: true,
            servers: vec![DevServer {
                name: "apache".into(),
                state: "running".into(),
                ..DevServer::default()
            }],
            services: vec![DevService {
                id: "apache".into(),
                name: "Apache".into(),
                versions: vec![DevVersion {
                    name: "2.4.68".into(),
                    state: "inUse".into(),
                }],
                ..DevService::default()
            }],
            ..DevStackView::default()
        };
        let server = told(view);
        assert_eq!(server.state, "running");
        assert_eq!(server.servers[0].software.as_deref(), Some("Apache 2.4.68"));
        assert!(server.requests.is_none() && server.issues.is_none());
    }
}
