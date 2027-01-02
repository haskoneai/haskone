//! The AI router as the Intelligence page shows and changes it: the models
//! it can route to, the providers and their keys, and the key apps use
//! (its own dashboard API, read through the sign-in it offers on
//! this computer only, `ai_connect::with_session`).
//!
//! A provider's key goes one way, into the router: what comes back is
//! masked by the router itself. The key apps use is masked here and leaves
//! only when the user copies it (`ai_connect::unified_key`).

use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::ai::{Answer, request};
use crate::ai_connect::with_session;
use crate::ai_costs;

pub mod endpoint;

/// What a model does. The router keeps each kind in a list of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ModelKind {
    #[default]
    Chat,
    Image,
    Video,
    /// Text to speech.
    Audio,
    /// Speech to text.
    Transcription,
    Embedding,
    Search,
    /// Models that answer yes-or-no and which-one questions.
    Decision,
}

impl ModelKind {
    pub const ALL: [Self; 8] = [
        Self::Chat,
        Self::Image,
        Self::Video,
        Self::Audio,
        Self::Transcription,
        Self::Embedding,
        Self::Search,
        Self::Decision,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Chat => "chat",
            Self::Image => "image",
            Self::Video => "video",
            Self::Audio => "audio",
            Self::Transcription => "transcription",
            Self::Embedding => "embedding",
            Self::Search => "search",
            Self::Decision => "decision",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RouterModel {
    /// The router's row number, unique within its kind.
    pub id: i64,
    pub kind: ModelKind,
    pub name: String,
    pub model: String,
    /// The provider's id (`RouterProvider::id`).
    pub provider: String,
    pub enabled: bool,
    /// Usable keys for it; 0: it cannot be used yet.
    pub keys: u32,
    /// Its place in the router's order, from 1; 0 where there is none.
    pub order: u32,
    pub context: Option<u64>,
    pub vision: bool,
    pub tools: bool,
    /// The free allowance as the router words it (`~6M`, `1000/month`).
    pub quota: String,
    pub requests_per_minute: Option<u64>,
    pub requests_per_day: Option<u64>,
    pub tokens_per_minute: Option<u64>,
    pub tokens_per_day: Option<u64>,
    /// The size of an embedding's vectors.
    pub dimensions: Option<u64>,
    /// The provider no longer offers it.
    pub retired: bool,
    /// The address of the endpoint the user added it with; empty for the
    /// router's own.
    pub address: String,
}

/// What using a model costs. One can be both: a free allowance that goes on
/// at the provider's prices once the account pays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cost {
    pub free: bool,
    pub paid: bool,
}

/// The provider whose models run on volunteers' computers.
const VOLUNTEERS: &str = "aihorde";

impl RouterModel {
    /// Whether it runs on this computer: an endpoint of the user's own at a
    /// loopback address (llama.cpp, Ollama, LM Studio).
    pub fn local(&self) -> bool {
        self.provider == CUSTOM
            && ["127.0.0.1", "localhost", "[::1]"]
                .iter()
                .any(|host| self.address.contains(host))
    }

    pub fn cost(&self) -> Cost {
        let (free, paid) = if self.provider == CUSTOM {
            // An endpoint of the user's own: this computer's costs nothing.
            let here = self.local();
            (here, !here)
        } else if ai_costs::PAID_ONLY.contains(&self.provider.as_str()) {
            (false, true)
        } else {
            // `:free` models are never billed, whatever the account pays for.
            let billed = ai_costs::FREE_THEN_PAID.contains(&self.provider.as_str())
                && !self.model.ends_with(":free");
            (true, billed)
        };
        Cost { free, paid }
    }

    /// Whether it runs on the computers of volunteers, who can read what
    /// they are sent.
    pub fn volunteers(&self) -> bool {
        self.provider == VOLUNTEERS
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RouterProvider {
    pub id: String,
    pub name: String,
    /// A web search service rather than a source of models.
    pub search: bool,
    /// Works without a key.
    pub keyless: bool,
    pub models: u32,
    /// Where its keys are made.
    pub page: String,
    /// What the router's makers say about its terms, in English.
    pub note: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RouterKey {
    pub id: i64,
    pub provider: String,
    pub label: String,
    /// `gsk_...1a2b`, as the router masks it.
    pub masked: String,
    /// `healthy`, `rate_limited`, `invalid`, `error` or `unknown`.
    pub status: String,
    pub enabled: bool,
    /// Stands for use without a key.
    pub keyless: bool,
    /// The address of an endpoint the user added.
    pub address: String,
    /// What it was used for this month.
    pub requests: u64,
    pub tokens: u64,
    pub error: String,
}

/// The router as last read.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RouterLook {
    pub models: Vec<RouterModel>,
    pub providers: Vec<RouterProvider>,
    pub keys: Vec<RouterKey>,
    /// Providers without a key that are not on yet, by name.
    pub free: Vec<String>,
    /// How it picks a chat model (`STRATEGIES`, or one set elsewhere).
    pub strategy: String,
    /// The key apps use, masked.
    pub app_key: String,
}

/// The ways to pick a chat model the page offers. `priority` follows the
/// order of the list.
pub const STRATEGIES: [&str; 5] = ["balanced", "smartest", "fastest", "reliable", "priority"];

/// The provider id of endpoints the user (or haskone) added.
pub const CUSTOM: &str = "custom";

const PROVIDER_PAGES: &str = include_str!("ai_router/providers.tsv");

/// Where a provider's keys are made, and the note on its terms.
pub fn provider_page(id: &str) -> Option<(&'static str, &'static str)> {
    PROVIDER_PAGES.lines().find_map(|line| {
        let mut parts = line.split('\t');
        (parts.next() == Some(id)).then(|| {
            (
                parts.next().unwrap_or_default(),
                parts.next().unwrap_or_default(),
            )
        })
    })
}

/// The first characters and the last four of a key; short ones not at all.
pub fn masked(key: &str) -> String {
    let count = key.chars().count();
    if count < 24 {
        return "••••".to_owned();
    }
    // Up to the last dash of the prefix (`sk-haskone-`), which is no secret.
    // A key without the product's says nothing about whose it is.
    let prefix = key
        .strip_prefix("sk-")
        .map_or("", |_| key)
        .char_indices()
        .take(20)
        .filter(|(_, c)| *c == '-')
        .last()
        .map_or("", |(at, _)| &key[..=at]);
    let tail: String = key.chars().skip(count - 4).collect();
    format!("{prefix}••••{tail}")
}

/// A figure the router gives as a number or leaves out; 0 means no limit.
fn limit(value: Option<f64>) -> Option<u64> {
    value.filter(|v| *v > 0.).map(|v| v as u64)
}

fn list<T: DeserializeOwned>(value: &Value) -> Vec<T> {
    // One row in a shape a later version changed must not hide the others.
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| T::deserialize(row).ok())
        .collect()
}

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[derive(Default)]
struct ChatRow {
    model_db_id: i64,
    platform: String,
    model_id: String,
    display_name: String,
    priority: f64,
    enabled: bool,
    key_count: u32,
    context_window: Option<f64>,
    supports_vision: bool,
    supports_tools: bool,
    monthly_token_budget: Option<String>,
    rpm_limit: Option<f64>,
    rpd_limit: Option<f64>,
    tpm_limit: Option<f64>,
    tpd_limit: Option<f64>,
    retired_upstream: Value,
    endpoint_scope: Option<String>,
}

/// `/api/fallback`: the chat models in the router's order.
pub fn parse_chat(value: &Value) -> Vec<RouterModel> {
    let mut rows: Vec<ChatRow> = list(value);
    rows.retain(|r| r.model_db_id > 0 && !r.model_id.is_empty());
    rows.sort_by(|a, b| a.priority.total_cmp(&b.priority));
    rows.into_iter()
        .enumerate()
        .map(|(at, row)| RouterModel {
            id: row.model_db_id,
            kind: ModelKind::Chat,
            name: named(row.display_name, &row.model_id),
            model: row.model_id,
            provider: row.platform,
            enabled: row.enabled,
            keys: row.key_count,
            order: at as u32 + 1,
            context: limit(row.context_window),
            vision: row.supports_vision,
            tools: row.supports_tools,
            quota: row.monthly_token_budget.unwrap_or_default(),
            requests_per_minute: limit(row.rpm_limit),
            requests_per_day: limit(row.rpd_limit),
            tokens_per_minute: limit(row.tpm_limit),
            tokens_per_day: limit(row.tpd_limit),
            dimensions: None,
            // `true`, or the day it was found gone.
            retired: match &row.retired_upstream {
                Value::Bool(gone) => *gone,
                Value::String(day) => !day.is_empty(),
                Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.),
                _ => false,
            },
            address: row.endpoint_scope.unwrap_or_default(),
        })
        .collect()
}

fn named(name: String, model: &str) -> String {
    if name.trim().is_empty() {
        model.to_owned()
    } else {
        name
    }
}

/// A row of the other lists, whose fields mostly share their names.
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct OtherRow {
    id: i64,
    platform: String,
    model_id: String,
    engine_id: String,
    display_name: String,
    modality: Option<ModelKind>,
    enabled: bool,
    priority: f64,
    key_count: u32,
    healthy_key_count: Option<u32>,
    keyless: bool,
    quota_label: Option<String>,
    context_window: Option<f64>,
    rpm_limit: Option<f64>,
    rpd_limit: Option<f64>,
    tpm_limit: Option<f64>,
    tpd_limit: Option<f64>,
}

impl OtherRow {
    fn model(self, kind: ModelKind) -> RouterModel {
        let model = if self.model_id.is_empty() {
            self.engine_id
        } else {
            self.model_id
        };
        RouterModel {
            id: self.id,
            kind: self.modality.unwrap_or(kind),
            name: named(self.display_name, &model),
            model,
            provider: self.platform,
            enabled: self.enabled,
            keys: self
                .healthy_key_count
                .unwrap_or(self.key_count)
                .max(u32::from(self.keyless)),
            order: self.priority.max(0.) as u32,
            quota: self.quota_label.unwrap_or_default(),
            context: limit(self.context_window),
            requests_per_minute: limit(self.rpm_limit),
            requests_per_day: limit(self.rpd_limit),
            tokens_per_minute: limit(self.tpm_limit),
            tokens_per_day: limit(self.tpd_limit),
            ..RouterModel::default()
        }
    }
}

/// The models of `kind` in `rows`; `/api/media` says the kind per row.
pub fn parse_others(rows: &Value, kind: ModelKind) -> Vec<RouterModel> {
    list::<OtherRow>(rows)
        .into_iter()
        .filter(|row| row.id > 0)
        .map(|row| row.model(kind))
        .collect()
}

/// `/api/embeddings`: families, each with the providers that serve it.
pub fn parse_embeddings(value: &Value) -> Vec<RouterModel> {
    value["families"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|family| {
            let dimensions = limit(family["dimensions"].as_f64());
            let context = limit(family["maxInputTokens"].as_f64());
            parse_others(&family["providers"], ModelKind::Embedding)
                .into_iter()
                .map(move |mut model| {
                    model.dimensions = dimensions;
                    model.context = context;
                    model
                })
        })
        .collect()
}

/// `/api/keys/providers`.
pub fn parse_providers(value: &Value) -> Vec<RouterProvider> {
    #[derive(Default, Deserialize)]
    #[serde(default, rename_all = "camelCase")]
    struct Row {
        platform: String,
        name: String,
        kind: String,
        keyless: bool,
        model_count: u32,
    }
    list::<Row>(&value["providers"])
        .into_iter()
        .filter(|row| !row.platform.is_empty())
        .map(|row| {
            let (page, note) = provider_page(&row.platform).unwrap_or_default();
            RouterProvider {
                name: named(row.name, &row.platform),
                id: row.platform,
                search: row.kind == "search",
                keyless: row.keyless,
                models: row.model_count,
                page: page.to_owned(),
                note: note.to_owned(),
            }
        })
        .collect()
}

/// `/api/keys`.
pub fn parse_keys(value: &Value) -> Vec<RouterKey> {
    #[derive(Default, Deserialize)]
    #[serde(default, rename_all = "camelCase")]
    struct Usage {
        requests: f64,
        tokens: f64,
    }
    #[derive(Default, Deserialize)]
    #[serde(default, rename_all = "camelCase")]
    struct Row {
        id: i64,
        platform: String,
        label: Option<String>,
        masked_key: String,
        status: String,
        enabled: bool,
        keyless: bool,
        base_url: Option<String>,
        monthly_usage: Usage,
        last_health_error: Option<String>,
    }
    list::<Row>(value)
        .into_iter()
        .filter(|row| row.id > 0)
        .map(|row| RouterKey {
            id: row.id,
            provider: row.platform,
            label: row.label.unwrap_or_default(),
            masked: if row.keyless {
                String::new()
            } else {
                row.masked_key
            },
            status: row.status,
            enabled: row.enabled,
            keyless: row.keyless,
            address: row.base_url.unwrap_or_default(),
            requests: row.monthly_usage.requests.max(0.) as u64,
            tokens: row.monthly_usage.tokens.max(0.) as u64,
            error: row.last_health_error.unwrap_or_default(),
        })
        .collect()
}

const WAIT: Duration = Duration::from_secs(5);
/// Hundreds of models at about a kilobyte each.
const MOST: u64 = 8 * 1024 * 1024;

pub(crate) fn json_of(answer: &Answer) -> Option<Value> {
    (answer.status == 200)
        .then(|| serde_json::from_str(&answer.body).ok())
        .flatten()
}

pub(crate) fn get(port: u16, token: &str, path: &str) -> Option<Value> {
    json_of(&request(port, "GET", path, Some(token), None, WAIT, MOST)?)
}

/// Reads the router on `port`. A list a version of it does not have is
/// left empty; without its models and keys there is nothing to show.
pub fn look(port: u16) -> Result<RouterLook, String> {
    with_session(port, |token| {
        let read = |path: &str| get(port, token, path);
        let gave_none = || "the AI router gave no list".to_owned();
        let mut models = parse_chat(&read("/api/fallback").ok_or_else(gave_none)?);
        if let Some(value) = read("/api/media") {
            models.extend(parse_others(&value["models"], ModelKind::Image));
        }
        models.extend(parse_embeddings(
            &read("/api/embeddings").unwrap_or_default(),
        ));
        for (path, inside, kind) in [
            ("/api/search/engines", "engines", ModelKind::Search),
            ("/api/decisions/models", "models", ModelKind::Decision),
        ] {
            if let Some(value) = read(path) {
                let rows = value.get(inside).unwrap_or(&value);
                models.extend(parse_others(rows, kind));
            }
        }
        let text = |value: Option<Value>, name: &str| {
            value
                .and_then(|v| v.get(name)?.as_str().map(str::to_owned))
                .unwrap_or_default()
        };
        Ok(RouterLook {
            models,
            providers: parse_providers(&read("/api/keys/providers").unwrap_or_default()),
            keys: parse_keys(&read("/api/keys").ok_or_else(gave_none)?),
            free: read("/api/keys/keyless-available")
                .iter()
                .flat_map(|v| v["providers"].as_array().into_iter().flatten())
                .filter_map(|p| p["name"].as_str().or_else(|| p["platform"].as_str()))
                .map(str::to_owned)
                .collect(),
            strategy: text(read("/api/fallback/routing"), "strategy"),
            app_key: masked(&text(read("/api/settings/api-key"), "apiKey")),
        })
    })?
}

/// What the page may change. Not `Debug`: `AddKey` and `AddEndpoint` carry
/// a key.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase", tag = "do")]
pub enum RouterChange {
    Model {
        kind: ModelKind,
        id: i64,
        on: bool,
    },
    /// To the front of the router's order.
    First {
        id: i64,
    },
    Strategy {
        name: String,
    },
    AddKey {
        provider: String,
        key: String,
    },
    /// A provider of the user's own (`endpoint`); without models, all the
    /// chat models it lists.
    AddEndpoint {
        address: String,
        name: String,
        key: String,
        models: Vec<String>,
    },
    Key {
        id: i64,
        on: bool,
    },
    RemoveKey {
        id: i64,
    },
    CheckKey {
        id: i64,
    },
    CheckKeys,
    /// Turns on every provider that needs no key.
    Free,
    /// Makes a new key for apps; the one before stops working.
    NewAppKey,
}

/// The request that carries `change` out: method, path and body. None for
/// those that take more than one (`First`).
fn call(change: &RouterChange) -> Option<(&'static str, String, Value)> {
    Some(match change {
        RouterChange::Model { kind, id, on } => {
            let body = json!({ "enabled": on });
            match kind {
                // Both lists take the row's place in the order too.
                ModelKind::Chat | ModelKind::Embedding => return None,
                ModelKind::Search => ("PATCH", format!("/api/search/engines/{id}"), body),
                ModelKind::Decision => ("PATCH", format!("/api/decisions/models/{id}"), body),
                _ => ("PUT", format!("/api/media/{id}"), body),
            }
        }
        RouterChange::First { .. } | RouterChange::AddEndpoint { .. } => return None,
        RouterChange::Strategy { name } => (
            "PUT",
            "/api/fallback/routing".into(),
            json!({ "strategy": name }),
        ),
        RouterChange::AddKey { provider, key } => (
            "POST",
            "/api/keys".into(),
            json!({ "platform": provider, "key": key.trim() }),
        ),
        RouterChange::Key { id, on } => {
            ("PATCH", format!("/api/keys/{id}"), json!({ "enabled": on }))
        }
        RouterChange::RemoveKey { id } => ("DELETE", format!("/api/keys/{id}"), json!({})),
        RouterChange::CheckKey { id } => ("POST", format!("/api/health/check/{id}"), json!({})),
        RouterChange::CheckKeys => ("POST", "/api/health/check-all".into(), json!({})),
        RouterChange::Free => (
            "POST",
            "/api/keys/keyless-available/enable".into(),
            json!({}),
        ),
        RouterChange::NewAppKey => ("POST", "/api/settings/api-key/regenerate".into(), json!({})),
    })
}

/// The chat models' places with `id` first, as `PUT /api/fallback` takes
/// them; none when it is not in the list.
fn moved_first(models: &[RouterModel], id: i64) -> Option<Value> {
    let first = models.iter().find(|m| m.id == id)?;
    let rest = models.iter().filter(|m| m.id != id);
    Some(
        std::iter::once(first)
            .chain(rest)
            .enumerate()
            .map(|(at, m)| json!({"modelDbId": m.id, "priority": at + 1, "enabled": m.enabled}))
            .collect(),
    )
}

/// Checking a key asks its provider, and checking all of them asks each.
const CHECK: Duration = Duration::from_secs(60);
const CHECK_ALL: Duration = Duration::from_secs(300);

/// Carries `change` out on the router on `port`.
pub fn change(port: u16, change: &RouterChange) -> Result<(), String> {
    with_session(port, |token| {
        let send = |method: &str, path: &str, body: &Value, wait: Duration| {
            let body = body.to_string();
            let answer = request(port, method, path, Some(token), Some(&body), wait, MOST)
                .ok_or("the AI router did not answer")?;
            refused(&answer).map_or(Ok(()), Err)
        };
        let unknown = || "the AI router has no such model".to_owned();
        match change {
            RouterChange::Model {
                kind: ModelKind::Chat,
                id,
                on,
            } => {
                // The row's own figure: `order` only counts the rows.
                let rows = get(port, token, "/api/fallback").ok_or_else(unknown)?;
                let priority = rows
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|row| row["modelDbId"] == *id)
                    .map(|row| row["priority"].clone())
                    .ok_or_else(unknown)?;
                let body = json!([{"modelDbId": id, "priority": priority, "enabled": on}]);
                send("PUT", "/api/fallback", &body, WAIT)
            }
            RouterChange::Model {
                kind: ModelKind::Embedding,
                id,
                on,
            } => {
                let value = get(port, token, "/api/embeddings").ok_or_else(unknown)?;
                let models = parse_embeddings(&value);
                let model = models.iter().find(|m| m.id == *id).ok_or_else(unknown)?;
                let row = json!({"id": id, "priority": model.order, "enabled": on});
                send(
                    "PUT",
                    "/api/embeddings",
                    &json!({ "providers": [row] }),
                    WAIT,
                )
            }
            RouterChange::First { id } => {
                let models = parse_chat(&get(port, token, "/api/fallback").ok_or_else(unknown)?);
                let body = moved_first(&models, *id).ok_or_else(unknown)?;
                send("PUT", "/api/fallback", &body, WAIT)
            }
            RouterChange::AddEndpoint {
                address,
                name,
                key,
                models,
            } => {
                let mut models = models.clone();
                if models.is_empty() {
                    let body = endpoint::discovery(address, key).to_string();
                    let path = "/api/keys/custom/discover-models";
                    let answer = request(port, "POST", path, Some(token), Some(&body), CHECK, MOST)
                        .ok_or("the AI router did not answer")?;
                    if let Some(why) = refused(&answer) {
                        return Err(why);
                    }
                    models = serde_json::from_str(&answer.body)
                        .map(|answer| endpoint::offered(&answer))
                        .unwrap_or_default();
                }
                if models.is_empty() {
                    return Err(
                        "the provider lists no models: type the names of those to use".into(),
                    );
                }
                let body = endpoint::registration(address, name, key, &models);
                send("POST", "/api/keys/custom", &body, CHECK)
            }
            other => {
                let (method, path, body) = call(other).ok_or_else(unknown)?;
                let wait = match other {
                    RouterChange::CheckKeys => CHECK_ALL,
                    RouterChange::CheckKey { .. } | RouterChange::AddKey { .. } => CHECK,
                    _ => WAIT,
                };
                send(method, &path, &body, wait)
            }
        }
    })?
}

/// Why the router refused, in its own words when it gave some.
pub(crate) fn refused(answer: &Answer) -> Option<String> {
    if (200..300).contains(&answer.status) {
        return None;
    }
    let said = serde_json::from_str::<Value>(&answer.body)
        .ok()
        .and_then(|v| {
            let error = v.get("error")?;
            let text = error.get("message").unwrap_or(error);
            text.as_str().map(|text| text.chars().take(300).collect())
        });
    Some(said.unwrap_or_else(|| format!("the AI router refused (HTTP {})", answer.status)))
}

#[cfg(test)]
mod tests {
    use super::{
        ModelKind, RouterChange, RouterModel, call, masked, moved_first, parse_chat,
        parse_embeddings, parse_keys, parse_others, parse_providers, provider_page, refused,
    };
    use crate::ai::Answer;
    use serde_json::json;

    #[test]
    fn chat_models_keep_the_routers_order() {
        let rows = json!([
            {"modelDbId": 7, "platform": "groq", "modelId": "b", "displayName": "B", "priority": 20,
             "enabled": true, "keyCount": 1, "contextWindow": 131072, "supportsTools": true,
             "monthlyTokenBudget": "~6M", "rpmLimit": 30, "tpdLimit": null, "retiredUpstream": false},
            {"modelDbId": 3, "platform": "google", "modelId": "a", "displayName": "", "priority": 10,
             "enabled": false, "keyCount": 0},
            {"modelDbId": "broken"}
        ]);
        let models = parse_chat(&rows);
        assert_eq!(models.len(), 2);
        assert_eq!((models[0].id, models[0].order), (3, 1));
        assert_eq!(models[0].name, "a");
        assert_eq!(models[1].requests_per_minute, Some(30));
        assert_eq!(models[1].tokens_per_day, None);
        assert!(models[1].tools && !models[1].vision && !models[1].retired);
        let moved = moved_first(&models, 7).unwrap();
        assert_eq!(moved[0]["modelDbId"], 7);
        assert_eq!(moved[0]["priority"], 1);
        assert_eq!(moved[1]["enabled"], false);
        assert!(moved_first(&models, 99).is_none());
    }

    #[test]
    fn a_model_can_be_free_and_paid() {
        let cost = |provider: &str, model: &str, address: &str| {
            let model = RouterModel {
                provider: provider.into(),
                model: model.into(),
                address: address.into(),
                ..RouterModel::default()
            };
            let cost = model.cost();
            (cost.free, cost.paid)
        };
        assert_eq!(cost("groq", "a", ""), (true, true));
        assert_eq!(cost("openrouter", "a:free", ""), (true, false));
        assert_eq!(cost("kilo", "a", ""), (true, false));
        assert_eq!(cost("reka", "a", ""), (false, true));
        assert_eq!(
            cost("custom", "a", "http://127.0.0.1:31416/v1"),
            (true, false)
        );
        assert_eq!(
            cost("custom", "a", "https://api.contoso.example/v1"),
            (false, true)
        );
        let known = |id: &&str| provider_page(id).is_some();
        assert!(super::ai_costs::FREE_THEN_PAID.iter().all(&known));
        assert!(super::ai_costs::PAID_ONLY.iter().all(&known) && known(&super::VOLUNTEERS));
    }

    #[test]
    fn the_other_lists_are_read_by_kind() {
        let media = json!([
            {"id": 1, "platform": "x", "modelId": "draw", "displayName": "Draw", "modality": "image", "enabled": true, "keyCount": 2},
            {"id": 2, "platform": "x", "modelId": "hear", "displayName": "Hear", "modality": "transcription", "enabled": true, "keyCount": 0}
        ]);
        let media = parse_others(&media, ModelKind::Image);
        assert_eq!(media[1].kind, ModelKind::Transcription);
        let search = json!([{"id": 4, "platform": "ddg", "engineId": "ddg", "displayName": "DuckDuckGo", "enabled": true, "keyless": true}]);
        let search = parse_others(&search, ModelKind::Search);
        assert_eq!((search[0].model.as_str(), search[0].keys), ("ddg", 1));
        let embeddings = json!({"families": [{"family": "bge-m3", "dimensions": 1024, "maxInputTokens": 8192,
            "providers": [{"id": 9, "platform": "cloudflare", "modelId": "bge", "displayName": "BGE", "enabled": true}]}]});
        let embeddings = parse_embeddings(&embeddings);
        assert_eq!(embeddings[0].kind, ModelKind::Embedding);
        assert_eq!(embeddings[0].dimensions, Some(1024));
        assert!(parse_embeddings(&json!(null)).is_empty());
    }

    #[test]
    fn providers_and_keys_are_read() {
        let providers = parse_providers(&json!({"providers": [
            {"platform": "groq", "name": "Groq", "kind": "chat", "keyless": false, "modelCount": 8},
            {"platform": "tavily", "name": "Tavily", "kind": "search"}
        ]}));
        assert!(providers[0].page.starts_with("https://"));
        assert!(providers[1].search);
        let keys = parse_keys(&json!([
            {"id": 1, "platform": "groq", "label": null, "maskedKey": "gsk_...1a2b", "status": "healthy",
             "enabled": true, "keyless": false, "monthlyUsage": {"requests": 12, "tokens": 3400}},
            {"id": 2, "platform": "kilo", "maskedKey": "no-k...-key", "keyless": true, "enabled": true, "status": "unknown"}
        ]));
        assert_eq!((keys[0].requests, keys[0].tokens), (12, 3400));
        assert!(keys[1].masked.is_empty());
    }

    #[test]
    fn a_masked_key_shows_its_prefix_and_end_only() {
        let key = "sk-haskone-0123456789abcdef0123456789abcdef";
        assert_eq!(masked(key), "sk-haskone-••••cdef");
        assert_eq!(
            masked("freellmapi-0123456789abcdef0123456789abcdef"),
            "••••cdef"
        );
        assert_eq!(masked("sk-short"), "••••");
        assert_eq!(masked(""), "••••");
    }

    #[test]
    fn every_provider_page_is_https() {
        let lines = super::PROVIDER_PAGES.lines();
        assert!(lines.clone().count() > 50);
        for line in lines {
            assert!(
                line.split('\t').nth(1).unwrap().starts_with("https://"),
                "{line}"
            );
        }
        assert!(provider_page("nobody").is_none());
    }

    /// Live check: starts a router of its own from the unpacked program in
    /// `HASKONE_LIVE_ROUTER_HOME`, on a free port with a new database under
    /// `target`, and works through what the pages do. Turning on the
    /// providers without a key and the question need the network. Run with
    /// `--ignored`.
    #[test]
    #[ignore]
    fn live_router_carries_out_what_the_pages_ask() {
        use super::{change, look};
        use crate::ai_chat::{Part, Said, ask};
        use crate::{ai_connect, freellmapi};
        use std::{fs, net::TcpStream, path::PathBuf, process::Command, time::Duration};

        struct Running(std::process::Child);
        impl Drop for Running {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }

        let home = PathBuf::from(std::env::var("HASKONE_LIVE_ROUTER_HOME").unwrap());
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/live-router");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let client = root.join("client");
        freellmapi::brand_dashboard(&home, &client).unwrap();
        let script = root.join("run.mjs");
        let text = freellmapi::launcher(&home, &root.join("data"), &client, port);
        fs::write(&script, text).unwrap();
        for (file, text) in freellmapi::launcher_files(&root) {
            fs::write(file, text).unwrap();
        }
        let _running = Running(
            Command::new(home.join(freellmapi::EXE))
                .arg(&script)
                .env("ELECTRON_RUN_AS_NODE", "1")
                .spawn()
                .unwrap(),
        );
        for _ in 0..120 {
            if TcpStream::connect(("127.0.0.1", port)).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(250));
        }

        let first = look(port).unwrap();
        assert!(!first.models.is_empty() && !first.providers.is_empty());
        let key = ai_connect::unified_key(port).unwrap();
        assert!(key.starts_with(&freellmapi::key_prefix()));
        change(port, &RouterChange::NewAppKey).unwrap();
        let next = ai_connect::unified_key(port).unwrap();
        assert!(next != key && next.starts_with(&freellmapi::key_prefix()));

        let model = first
            .models
            .iter()
            .find(|m| m.kind == ModelKind::Chat && m.enabled)
            .unwrap();
        let set = |on| RouterChange::Model {
            kind: ModelKind::Chat,
            id: model.id,
            on,
        };
        let is_on = || {
            let now = look(port).unwrap();
            now.models
                .iter()
                .any(|m| m.kind == ModelKind::Chat && m.id == model.id && m.enabled)
        };
        change(port, &set(false)).unwrap();
        assert!(!is_on());
        change(port, &set(true)).unwrap();
        assert!(is_on());
        for name in super::STRATEGIES {
            let name = name.to_owned();
            change(port, &RouterChange::Strategy { name: name.clone() }).unwrap();
            assert_eq!(look(port).unwrap().strategy, name);
        }

        let before = look(port).unwrap().keys.len();
        let added = RouterChange::AddKey {
            provider: "groq".into(),
            key: "gsk_not_a_real_key_0000".into(),
        };
        change(port, &added).unwrap();
        let keys = look(port).unwrap().keys;
        assert_eq!(keys.len(), before + 1);
        let id = keys.iter().find(|k| k.provider == "groq").unwrap().id;
        change(port, &RouterChange::Key { id, on: false }).unwrap();
        let keys = look(port).unwrap().keys;
        assert!(keys.iter().any(|k| k.id == id && !k.enabled));
        change(port, &RouterChange::RemoveKey { id }).unwrap();
        assert_eq!(look(port).unwrap().keys.len(), before);

        // Which need no key it learns from the list of models it gets some
        // seconds after its start. It turns none on by itself.
        std::thread::sleep(Duration::from_secs(14));
        assert!(!look(port).unwrap().keys.iter().any(|k| k.keyless));
        let keyless = || {
            let keys = look(port).unwrap().keys;
            keys.into_iter().find(|k| k.keyless)
        };
        for _ in 0..40 {
            if keyless().is_some() {
                break;
            }
            change(port, &RouterChange::Free).unwrap();
            std::thread::sleep(Duration::from_secs(1));
        }
        let free = keyless().unwrap();
        change(port, &RouterChange::RemoveKey { id: free.id }).unwrap();
        // The page's own button for one of them.
        let turned_on = RouterChange::AddKey {
            provider: free.provider.clone(),
            key: String::new(),
        };
        change(port, &turned_on).unwrap();
        let keys = look(port).unwrap().keys;
        assert!(
            keys.iter()
                .any(|k| k.keyless && k.provider == free.provider)
        );
        // It counts the keys in use anew every five seconds.
        std::thread::sleep(Duration::from_secs(6));
        let said = [Said {
            user: true,
            text: "Reply with the word hello.".into(),
            pictures: Vec::new(),
        }];
        let (mut named, mut text) = (false, String::new());
        ask(port, &next, ai_connect::MODEL, &said, &mut |part| {
            match part {
                Some(Part::Model(_)) => named = true,
                Some(Part::Text(more)) => text.push_str(&more),
                None => {}
            }
            true
        })
        .unwrap();
        assert!(named && !text.trim().is_empty());
        assert!(ask(port, "wrong", ai_connect::MODEL, &said, &mut |_| true).is_err());
    }

    #[test]
    fn changes_become_the_routers_requests() {
        let (method, path, body) = call(&RouterChange::AddKey {
            provider: "groq".into(),
            key: " gsk_x ".into(),
        })
        .unwrap();
        assert_eq!((method, path.as_str()), ("POST", "/api/keys"));
        assert_eq!(body, json!({"platform": "groq", "key": "gsk_x"}));
        let media = RouterChange::Model {
            kind: ModelKind::Video,
            id: 5,
            on: false,
        };
        assert_eq!(call(&media).unwrap().1, "/api/media/5");
        let told = refused(&Answer {
            status: 400,
            body: r#"{"error":{"message":"key is required"}}"#.into(),
        });
        assert_eq!(told.as_deref(), Some("key is required"));
        assert!(
            refused(&Answer {
                status: 201,
                body: String::new()
            })
            .is_none()
        );
    }
}
