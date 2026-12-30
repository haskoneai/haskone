//! The local web server's logs, for AI clients (`argus_app::automation`) and
//! the Localhost page's log panel. Kept apart from `automation_server`, which
//! reads the page through `commands`, so `commands` can call it without a cycle.

use std::sync::LazyLock;

use argus_app::automation::local_server::LocalLogs;
use argus_app::automation::log_look::{LogLook, LogReader};
use haskone_core::stack::has_config;

use crate::native_runtime::Host;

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
