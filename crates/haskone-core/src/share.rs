//! Sharing haskone AI with other devices on the network
//! (docs/project/network-and-ai.md, "Sharing on the network"): the keys the
//! owner makes for them, each with its own limits and end, and what each
//! has used. The router's own key never leaves this PC: the gateway
//! (`gateway`) takes a sharing key from a device and asks the router with
//! the router's key in its place.
//!
//! A key is shown once, when it is made; only its SHA-256 is kept. The
//! store is a JSON file in the stack's data folder (`data/share/`), and
//! what it holds never goes into the logs.

pub mod apps;
pub mod client;
pub mod firewall;
pub mod gateway;
pub mod http;

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The port the gateway listens on, next to the router's.
pub const DEFAULT_PORT: u16 = crate::ports::SHARE;
/// What every sharing key starts with, so it is told from the router's.
pub const PREFIX: &str = concat!("sk-", haskone_brand::stem!(), "-share-");

/// The folder of the store, in the stack's data folder.
pub fn folder(data: &Path) -> PathBuf {
    data.join("share")
}

fn file(data: &Path) -> PathBuf {
    folder(data).join("share.json")
}

/// Everything the store keeps.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Store {
    /// Whether the gateway also listens on the network.
    pub on: bool,
    /// The port it listens on; the default when none.
    pub port: Option<u16>,
    /// Whether the firewall rule was added (by this app, after the owner's yes).
    pub firewall: bool,
    /// Whether that rule covers the ports of shared builds too.
    pub apps_firewall: bool,
    pub keys: Vec<Key>,
    /// The builds shared, each with its port.
    pub apps: Vec<apps::App>,
}

/// One key for devices, without the key itself.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Key {
    /// Stable id, for the dashboard's buttons.
    pub id: String,
    /// The owner's name for it: a person, a room, a device.
    pub name: String,
    /// SHA-256 of the key, hex.
    pub hash: String,
    /// The key's last four characters, to tell keys apart.
    pub ends: String,
    /// Seconds since 1970 (UTC).
    pub made: u64,
    /// When it stops working, in seconds since 1970; none for never.
    pub expires: Option<u64>,
    /// The most requests a day; none for no limit.
    pub requests_per_day: Option<u64>,
    /// The most tokens (asked and answered) a day; none for no limit.
    pub tokens_per_day: Option<u64>,
    pub revoked: bool,
    pub usage: Usage,
}

/// What a key has used.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Usage {
    /// The day the counts for today are for (days since 1970, local time).
    pub day: i64,
    pub requests_today: u64,
    pub tokens_today: u64,
    pub requests: u64,
    pub tokens: u64,
    /// When a device last used it, in seconds since 1970.
    pub last_seen: Option<u64>,
    /// The network address it came from last.
    pub last_address: Option<String>,
    /// The addresses it has come from, newest first (at most [`ADDRESSES`]).
    pub addresses: Vec<String>,
}

/// How many addresses a key remembers.
pub const ADDRESSES: usize = 8;

/// What the owner asks for when making a key.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NewKey {
    pub name: String,
    /// Days until it ends; none or 0 for never.
    pub days: Option<u64>,
    pub requests_per_day: Option<u64>,
    pub tokens_per_day: Option<u64>,
}

/// Why a key is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Unknown,
    Revoked,
    Expired,
    Requests,
    Tokens,
}

impl Refusal {
    /// The HTTP status and the message the device sees.
    pub fn answer(self) -> (u16, &'static str) {
        match self {
            Self::Unknown => (401, "This key is not known here."),
            Self::Revoked => (401, "This key was turned off by the owner."),
            Self::Expired => (401, "This key has expired."),
            Self::Requests => (429, "This key has used its requests for today."),
            Self::Tokens => (429, "This key has used its tokens for today."),
        }
    }
}

/// SHA-256 of `key`, hex.
pub fn hash(key: &str) -> String {
    Sha256::digest(key.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A new key from `random` bytes (32 of them, from the system's source).
pub fn key_from(random: &[u8; 32]) -> String {
    const DIGITS: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
    let mut key = String::from(PREFIX);
    for byte in random {
        key.push(DIGITS[usize::from(*byte) % DIGITS.len()] as char);
    }
    key
}

impl Store {
    pub fn load(data: &Path) -> Self {
        fs::read_to_string(file(data))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, data: &Path) -> Result<(), String> {
        let folder = folder(data);
        fs::create_dir_all(&folder)
            .map_err(|e| format!("cannot create the sharing folder: {e}"))?;
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let temp = folder.join("share.json.tmp");
        fs::write(&temp, text).map_err(|e| format!("cannot save the sharing keys: {e}"))?;
        fs::rename(&temp, file(data)).map_err(|e| format!("cannot save the sharing keys: {e}"))
    }

    pub fn port(&self) -> u16 {
        self.port.unwrap_or(DEFAULT_PORT)
    }

    /// Makes a key: the store keeps its hash, the key itself is returned
    /// to be shown once.
    pub fn make(&mut self, asked: &NewKey, random: &[u8; 32], now: u64) -> (String, Key) {
        let key = key_from(random);
        let name = asked.name.trim();
        let entry = Key {
            id: hash(&key)[..12].to_owned(),
            name: if name.is_empty() {
                "Device".to_owned()
            } else {
                name.chars().take(60).collect()
            },
            hash: hash(&key),
            ends: key[key.len() - 4..].to_owned(),
            made: now,
            expires: asked.days.filter(|d| *d > 0).map(|d| now + d * 86_400),
            requests_per_day: asked.requests_per_day.filter(|n| *n > 0),
            tokens_per_day: asked.tokens_per_day.filter(|n| *n > 0),
            revoked: false,
            usage: Usage::default(),
        };
        self.keys.push(entry.clone());
        (key, entry)
    }

    /// Gives the entry `id` a new key, to show again for a device: its name,
    /// limits, end and counts stay, and the old key stops working.
    pub fn renew(&mut self, id: &str, random: &[u8; 32]) -> Option<(String, Key)> {
        let entry = self.find_mut(id)?;
        let key = key_from(random);
        entry.hash = hash(&key);
        entry.ends = key[key.len() - 4..].to_owned();
        Some((key, entry.clone()))
    }

    pub fn find(&self, id: &str) -> Option<&Key> {
        self.keys.iter().find(|k| k.id == id)
    }

    pub fn find_mut(&mut self, id: &str) -> Option<&mut Key> {
        self.keys.iter_mut().find(|k| k.id == id)
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.keys.len();
        self.keys.retain(|k| k.id != id);
        self.keys.len() != before
    }

    /// The key a device gave, when it may ask now; why not, else.
    pub fn check(&mut self, key: &str, now: u64, day: i64) -> Result<&mut Key, Refusal> {
        let hashed = hash(key);
        let entry = self
            .keys
            .iter_mut()
            .find(|k| k.hash == hashed)
            .ok_or(Refusal::Unknown)?;
        entry.usage.roll(day);
        if entry.revoked {
            return Err(Refusal::Revoked);
        }
        if entry.expires.is_some_and(|end| now >= end) {
            return Err(Refusal::Expired);
        }
        if entry
            .requests_per_day
            .is_some_and(|most| entry.usage.requests_today >= most)
        {
            return Err(Refusal::Requests);
        }
        if entry
            .tokens_per_day
            .is_some_and(|most| entry.usage.tokens_today >= most)
        {
            return Err(Refusal::Tokens);
        }
        Ok(entry)
    }

    /// Whether the key hashed as `hashed` still opens shared builds. The
    /// limits a day are for the AI only.
    pub fn opens(&self, hashed: &str, now: u64) -> bool {
        self.keys
            .iter()
            .find(|k| k.hash == hashed)
            .is_some_and(|k| !k.revoked && k.expires.is_none_or(|end| now < end))
    }

    /// The shared builds other devices can reach while sharing is on, each
    /// with its address on the network.
    pub fn open_apps(&self) -> Vec<(String, String)> {
        if !self.on || self.apps.is_empty() {
            return Vec::new();
        }
        let Some(ip) = gateway::network_address() else {
            return Vec::new();
        };
        let address = |app: &apps::App| (app.name.clone(), format!("http://{ip}:{}", app.port));
        self.apps.iter().map(address).collect()
    }

    /// Counts a request with the key whose hash is `hashed`, from `address`.
    pub fn count(&mut self, hashed: &str, tokens: u64, address: &str, now: u64, day: i64) {
        if let Some(entry) = self.keys.iter_mut().find(|k| k.hash == hashed) {
            entry.usage.roll(day);
            let usage = &mut entry.usage;
            usage.requests_today += 1;
            usage.tokens_today += tokens;
            usage.requests += 1;
            usage.tokens += tokens;
            usage.last_seen = Some(now);
            usage.last_address = Some(address.to_owned());
            usage.addresses.retain(|a| a != address);
            usage.addresses.insert(0, address.to_owned());
            usage.addresses.truncate(ADDRESSES);
        }
    }

    /// Brings every key's counts for today up to `day`.
    pub fn roll(&mut self, day: i64) {
        for key in &mut self.keys {
            key.usage.roll(day);
        }
    }
}

impl Usage {
    fn roll(&mut self, day: i64) {
        if self.day != day {
            self.day = day;
            self.requests_today = 0;
            self.tokens_today = 0;
        }
    }
}

/// The tokens an answer from the router says it used: the last `usage`
/// object in it (a streamed answer gives it in its last chunk), its
/// `total_tokens`, else prompt and completion tokens added.
pub fn tokens_in(answer: &str) -> u64 {
    let Some(at) = answer.rfind("\"usage\"") else {
        return 0;
    };
    let rest = &answer[at..];
    let number = |name: &str| -> Option<u64> {
        let found = rest.find(&format!("\"{name}\""))?;
        let after = rest[found + name.len() + 2..]
            .trim_start()
            .strip_prefix(':')?
            .trim_start();
        let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
        digits.parse().ok()
    };
    number("total_tokens")
        .or_else(|| Some(number("prompt_tokens")? + number("completion_tokens").unwrap_or(0)))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::{NewKey, PREFIX, Refusal, Store, hash, key_from, tokens_in};

    const DAY: u64 = 86_400;

    fn store_with(asked: NewKey) -> (Store, String) {
        let mut store = Store::default();
        let (key, _) = store.make(&asked, &[7; 32], 1_000 * DAY);
        (store, key)
    }

    #[test]
    fn a_key_is_kept_only_as_its_hash() {
        let (store, key) = store_with(NewKey {
            name: "Kitchen tablet".into(),
            ..NewKey::default()
        });
        assert!(key.starts_with(PREFIX));
        assert_eq!(key.len(), PREFIX.len() + 32);
        let saved = serde_json::to_string(&store).unwrap();
        assert!(!saved.contains(&key));
        assert_eq!(store.keys[0].hash, hash(&key));
        assert_eq!(store.keys[0].ends, key[key.len() - 4..]);
    }

    #[test]
    fn a_renewed_key_replaces_the_old_one_and_keeps_the_rest() {
        let (mut store, old) = store_with(NewKey {
            name: "Kitchen tablet".into(),
            requests_per_day: Some(5),
            ..NewKey::default()
        });
        let now = 1_000 * DAY;
        store.count(&hash(&old), 10, "192.0.2.20", now, 1000);
        let before = store.keys[0].clone();
        let (new, entry) = store.renew(&before.id, &[9; 32]).unwrap();
        assert_eq!(store.check(&old, now, 1000).err(), Some(Refusal::Unknown));
        assert!(!store.opens(&hash(&old), now));
        assert!(store.check(&new, now, 1000).is_ok());
        assert_eq!(entry.ends, new[new.len() - 4..]);
        assert_eq!((&entry.id, &entry.name), (&before.id, &before.name));
        assert_eq!(entry.usage, before.usage);
        assert_eq!(entry.requests_per_day, Some(5));
        assert!(!serde_json::to_string(&store).unwrap().contains(&new));
        assert!(store.renew("nope", &[3; 32]).is_none());
    }

    #[test]
    fn different_randomness_gives_different_keys() {
        assert_ne!(key_from(&[1; 32]), key_from(&[2; 32]));
    }

    #[test]
    fn unknown_revoked_and_expired_keys_are_refused() {
        let (mut store, key) = store_with(NewKey {
            days: Some(7),
            ..NewKey::default()
        });
        let now = 1_000 * DAY;
        assert_eq!(
            store.check("sk-other", now, 1000).err(),
            Some(Refusal::Unknown)
        );
        assert!(store.check(&key, now + 6 * DAY, 1006).is_ok());
        assert_eq!(
            store.check(&key, now + 7 * DAY, 1007).err(),
            Some(Refusal::Expired)
        );
        let id = store.keys[0].id.clone();
        store.find_mut(&id).unwrap().revoked = true;
        assert_eq!(store.check(&key, now, 1000).err(), Some(Refusal::Revoked));
        assert!(!store.opens(&hash(&key), now));
    }

    #[test]
    fn a_key_opens_builds_until_it_ends_whatever_its_limits() {
        let (mut store, key) = store_with(NewKey {
            days: Some(7),
            requests_per_day: Some(1),
            ..NewKey::default()
        });
        let (hashed, now) = (hash(&key), 1_000 * DAY);
        store.count(&hashed, 10, "192.0.2.20", now, 1000);
        assert!(store.check(&key, now, 1000).is_err());
        assert!(store.opens(&hashed, now) && !store.opens(&hashed, now + 7 * DAY));
        assert!(!store.opens("other", now));
    }

    #[test]
    fn limits_count_per_day_and_reset_the_next() {
        let (mut store, key) = store_with(NewKey {
            requests_per_day: Some(2),
            tokens_per_day: Some(100),
            ..NewKey::default()
        });
        let hashed = hash(&key);
        let now = 1_000 * DAY;
        store.count(&hashed, 10, "192.0.2.20", now, 1000);
        assert!(store.check(&key, now, 1000).is_ok());
        store.count(&hashed, 10, "192.0.2.21", now, 1000);
        assert_eq!(store.check(&key, now, 1000).err(), Some(Refusal::Requests));
        // A new day starts over; the totals stay.
        assert!(store.check(&key, now + DAY, 1001).is_ok());
        store.count(&hashed, 150, "192.0.2.20", now + DAY, 1001);
        assert_eq!(
            store.check(&key, now + DAY, 1001).err(),
            Some(Refusal::Tokens)
        );
        let usage = &store.keys[0].usage;
        assert_eq!((usage.requests, usage.tokens), (3, 170));
        assert_eq!(usage.addresses, ["192.0.2.20", "192.0.2.21"]);
    }

    #[test]
    fn no_limits_when_none_or_zero() {
        let (mut store, key) = store_with(NewKey {
            requests_per_day: Some(0),
            days: Some(0),
            ..NewKey::default()
        });
        let hashed = hash(&key);
        for _ in 0..50 {
            store.count(&hashed, 1_000, "192.0.2.30", 1_000 * DAY, 1000);
        }
        assert!(store.check(&key, 5_000 * DAY, 1000).is_ok());
    }

    #[test]
    fn tokens_are_read_from_plain_and_streamed_answers() {
        let plain = r#"{"choices":[],"usage":{"prompt_tokens":12,"completion_tokens":30,"total_tokens":42}}"#;
        assert_eq!(tokens_in(plain), 42);
        let streamed = "data: {\"choices\":[{\"delta\":{\"content\":\"hi\"}}]}\n\n\
                        data: {\"choices\":[],\"usage\": {\"prompt_tokens\": 5, \"completion_tokens\": 7}}\n\ndata: [DONE]\n\n";
        assert_eq!(tokens_in(streamed), 12);
        assert_eq!(tokens_in("{\"choices\":[]}"), 0);
    }
}
