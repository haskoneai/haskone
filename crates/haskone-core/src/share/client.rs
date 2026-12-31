//! The sharing gateway as the app's Routing page reads and changes it: the
//! same requests the dashboard makes (`gateway::admin`), on this computer
//! only. The gateway alone writes the store, so the page and the dashboard
//! never overwrite each other.
//!
//! A new key's text comes back once, in the answer that makes it, and goes
//! nowhere but to the page.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::apps;
use crate::ai::{Answer, request};
use crate::ai_router::refused;

/// How long the gateway may take to answer.
const WAIT: Duration = Duration::from_secs(5);
/// Turning sharing on can wait for the owner's answer to Windows.
const OWNER_WAIT: Duration = Duration::from_secs(300);
const MOST: u64 = 4 << 20;

/// What the gateway says about sharing.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ShareLook {
    /// Whether the network can reach it.
    pub on: bool,
    pub port: u16,
    /// Whether the firewall rule covers the ports of shared apps.
    pub apps_firewall: bool,
    /// The address for other devices, also while off; none off a private network.
    pub address: Option<String>,
    /// The same for OpenAI-compatible apps.
    pub api: Option<String>,
    pub keys: Vec<ShareKey>,
    pub apps: Vec<ShareApp>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ShareKey {
    pub id: String,
    pub name: String,
    /// The key's last four characters.
    pub ends: String,
    /// Seconds since 1970, as the other times here.
    pub made: u64,
    pub expires: Option<u64>,
    pub requests_per_day: Option<u64>,
    pub tokens_per_day: Option<u64>,
    pub revoked: bool,
    pub usage: ShareUsage,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ShareUsage {
    pub requests_today: u64,
    pub tokens_today: u64,
    pub requests: u64,
    pub tokens: u64,
    pub last_seen: Option<u64>,
    pub last_address: Option<String>,
    pub addresses: Vec<String>,
}

/// A build of the local server that can be shared.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ShareApp {
    pub name: String,
    pub kind: String,
    pub shared: bool,
    pub address: Option<String>,
}

impl ShareKey {
    /// Whether it lets a device in at `now` (its limits a day aside).
    pub fn works(&self, now: u64) -> bool {
        !self.revoked && !self.ended(now)
    }

    pub fn ended(&self, now: u64) -> bool {
        self.expires.is_some_and(|end| now >= end)
    }
}

/// A key as it was made: its text shows this once.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ShareMade {
    pub key: String,
    pub entry: ShareKey,
}

impl std::fmt::Debug for ShareMade {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShareMade").finish_non_exhaustive()
    }
}

/// What the page asks for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "do")]
pub enum ShareChange {
    On,
    Off,
    #[serde(rename_all = "camelCase")]
    Make {
        name: String,
        /// Days until it ends; none for never.
        days: Option<u64>,
        requests_per_day: Option<u64>,
        tokens_per_day: Option<u64>,
    },
    Key {
        id: String,
        on: bool,
    },
    /// A new key for an entry, in place of its old one.
    Renew {
        id: String,
    },
    Remove {
        id: String,
    },
    App {
        name: String,
        on: bool,
    },
    /// The new key was copied: it is not shown again.
    Done,
}

/// The link that opens the guest page with `key` signed in.
pub fn guest_link(address: &str, key: &str) -> String {
    format!("{address}/#key={key}")
}

/// Sharing as it stands; none when the gateway does not answer.
pub fn look(port: u16) -> Option<ShareLook> {
    let answer = request(port, "GET", "/haskone/share", None, None, WAIT, MOST)?;
    if refused(&answer).is_some() {
        return None;
    }
    serde_json::from_str(&answer.body).ok()
}

/// Whether `id` can stand in a path: what the store makes ids and app names from.
fn plain(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

/// The request for `change`: its method, path and body; none for one the
/// gateway has no part in, or with a name that cannot be one of its own.
fn asks(change: &ShareChange) -> Option<(&'static str, String, Option<String>)> {
    let post = |path: String| Some(("POST", format!("/haskone/share/{path}"), None));
    match change {
        ShareChange::On => post("on".into()),
        ShareChange::Off => post("off".into()),
        ShareChange::Make {
            name,
            days,
            requests_per_day,
            tokens_per_day,
        } => Some((
            "POST",
            "/haskone/share/keys".into(),
            Some(
                json!({
                    "name": name,
                    "days": days,
                    "requestsPerDay": requests_per_day,
                    "tokensPerDay": tokens_per_day,
                })
                .to_string(),
            ),
        )),
        ShareChange::Key { id, on } if plain(id) => post(format!(
            "keys/{id}/{}",
            if *on { "restore" } else { "revoke" }
        )),
        ShareChange::Renew { id } if plain(id) => post(format!("keys/{id}/renew")),
        ShareChange::Remove { id } if plain(id) => {
            Some(("DELETE", format!("/haskone/share/keys/{id}"), None))
        }
        ShareChange::App { name, on } if plain(name) => post(format!(
            "apps/{name}/{}",
            if *on { "share" } else { "unshare" }
        )),
        _ => None,
    }
}

/// Carries out `change`; the new key when it made one.
pub fn change(port: u16, change: &ShareChange) -> Result<Option<ShareMade>, String> {
    let Some((method, path, body)) = asks(change) else {
        return Ok(None);
    };
    let wait = match change {
        ShareChange::On | ShareChange::App { on: true, .. } => OWNER_WAIT,
        _ => WAIT,
    };
    let answer: Answer = request(port, method, &path, None, body.as_deref(), wait, MOST)
        .ok_or_else(|| "The sharing service does not answer.".to_owned())?;
    if let Some(said) = refused(&answer) {
        return Err(said);
    }
    Ok(match change {
        ShareChange::Make { .. } | ShareChange::Renew { .. } => {
            serde_json::from_str(&answer.body).ok()
        }
        _ => None,
    })
}

/// How many apps can be shared at a time.
pub fn most_apps() -> usize {
    apps::PORTS.count()
}

/// A QR code of `text`: how many squares a side has, and row after row
/// whether each is dark. None when the text is too long for one.
pub fn qr(text: &str) -> Option<(usize, Vec<bool>)> {
    let code = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::M).ok()?;
    let dark = code
        .to_colors()
        .into_iter()
        .map(|c| c == qrcode::Color::Dark)
        .collect();
    Some((code.width(), dark))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_change_asks_the_gateway_for_the_right_thing() {
        let on = |on| ShareChange::Key {
            id: "a1b2".into(),
            on,
        };
        assert_eq!(
            asks(&on(true)).unwrap().1,
            "/haskone/share/keys/a1b2/restore"
        );
        assert_eq!(
            asks(&on(false)).unwrap().1,
            "/haskone/share/keys/a1b2/revoke"
        );
        assert_eq!(
            asks(&ShareChange::Renew { id: "a1b2".into() }).unwrap().1,
            "/haskone/share/keys/a1b2/renew"
        );
        let (method, path, _) = asks(&ShareChange::Remove { id: "a1b2".into() }).unwrap();
        assert_eq!(
            (method, path.as_str()),
            ("DELETE", "/haskone/share/keys/a1b2")
        );
        let app = ShareChange::App {
            name: "contoso-shop".into(),
            on: true,
        };
        assert_eq!(
            asks(&app).unwrap().1,
            "/haskone/share/apps/contoso-shop/share"
        );
        assert!(asks(&ShareChange::Done).is_none());
    }

    #[test]
    fn a_name_that_would_change_the_path_is_not_sent() {
        for id in ["", "../on", "a/b", "a b", "a\r\nHost: x"] {
            assert!(asks(&ShareChange::Remove { id: id.into() }).is_none());
        }
    }

    #[test]
    fn a_key_stops_when_off_or_at_its_end() {
        let mut key = ShareKey {
            expires: Some(100),
            ..ShareKey::default()
        };
        assert!(key.works(99));
        assert!(!key.works(100) && key.ended(100));
        key.expires = None;
        key.revoked = true;
        assert!(!key.works(1) && !key.ended(1));
    }

    #[test]
    fn a_qr_code_is_square_with_its_three_corners() {
        let link = guest_link("http://192.0.2.10:31416", &"k".repeat(48));
        let (side, dark) = qr(&link).unwrap();
        assert_eq!(dark.len(), side * side);
        // The outer ring of each corner mark is dark.
        for (x, y) in [(0, 0), (side - 7, 0), (0, side - 7)] {
            assert!((0..7).all(|i| dark[y * side + x + i] && dark[(y + i) * side + x]));
        }
    }
}
