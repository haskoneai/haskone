//! Sharing haskone AI and the builds with the network, for the Routing
//! page: read from the gateway and changed through it
//! (`haskone_core::share::client`), which alone writes the keys.
//!
//! A new key's text is held in memory until the page says it was copied;
//! it is neither saved nor logged.

use std::sync::{Mutex, MutexGuard};

use haskone_core::share::client::{self, ShareChange, ShareMade};
use haskone_core::share::{DEFAULT_PORT, Store};
use haskone_core::stack::Stack;

use crate::dev_page::DevShare;
use crate::native_runtime::Host;

static MADE: Mutex<Option<ShareMade>> = Mutex::new(None);

fn made() -> MutexGuard<'static, Option<ShareMade>> {
    MADE.lock().unwrap_or_else(|e| e.into_inner())
}

/// The gateway's port: the store's, which can name another.
fn port(host: &Host) -> u16 {
    super::dev_stack::root(host)
        .ok()
        .and_then(|root| Stack::load(&root).ok())
        .map_or(DEFAULT_PORT, |stack| {
            Store::load(&stack.path("data")).port()
        })
}

pub fn dev_share(host: &Host) -> DevShare {
    DevShare {
        look: client::look(port(host)),
        made: made().clone(),
    }
}

/// Carries out a change; the page shows what came of it.
pub fn dev_share_change(host: &Host, change: ShareChange) -> Result<(), String> {
    if change == ShareChange::Done {
        *made() = None;
        return Ok(());
    }
    if let Some(new) = client::change(port(host), &change)? {
        *made() = Some(new);
    }
    Ok(())
}
