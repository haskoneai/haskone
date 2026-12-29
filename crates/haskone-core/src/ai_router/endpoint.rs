//! A provider of the user's own behind the AI router: any address that
//! answers as OpenAI's does, with the user's key and the models to use.
//! The router keeps the key; nothing here writes it anywhere.

use std::collections::HashSet;

use serde_json::{Value, json};

/// Providers offered by name: their address, and models to start with
/// where the provider lists none for a key alone.
pub const KNOWN: [(&str, &str, &str); 4] = [
    ("OpenAI", "https://api.openai.com/v1", ""),
    (
        "Anthropic",
        "https://api.anthropic.com/v1",
        "claude-opus-5-6, claude-sonnet-5-6, claude-haiku-5-5",
    ),
    ("DeepSeek", "https://api.deepseek.com/v1", ""),
    ("xAI", "https://api.x.ai/v1", ""),
];

/// The most models taken from a provider's own list.
const MOST: usize = 60;

/// What stops an address from being used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadAddress {
    /// Not a web address.
    Form,
    /// The key would cross the internet unencrypted.
    Unencrypted,
}

/// The address as the router takes it: without a final slash or the path
/// of one request. Over `http` only to this computer or a private network.
pub fn address(typed: &str) -> Result<String, BadAddress> {
    let typed = typed.trim().trim_end_matches('/');
    let typed = typed
        .strip_suffix("/chat/completions")
        .unwrap_or(typed)
        .trim_end_matches('/');
    let (secure, rest) = if let Some(rest) = typed.strip_prefix("https://") {
        (true, rest)
    } else if let Some(rest) = typed.strip_prefix("http://") {
        (false, rest)
    } else {
        return Err(BadAddress::Form);
    };
    let host = rest.split('/').next().unwrap_or_default();
    let odd = |c: char| c.is_whitespace() || c.is_control() || matches!(c, '@' | '?' | '#' | '\\');
    if host.is_empty() || rest.contains(odd) {
        return Err(BadAddress::Form);
    }
    let name = match host.strip_prefix('[') {
        Some(six) => six.split(']').next().unwrap_or_default(),
        None => host.split(':').next().unwrap_or_default(),
    };
    if !secure && !near(name) {
        return Err(BadAddress::Unencrypted);
    }
    Ok(typed.to_owned())
}

/// This computer or a private network's device.
fn near(host: &str) -> bool {
    use std::net::IpAddr;
    match host.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private(),
        Ok(IpAddr::V6(ip)) => ip.is_loopback() || ip.is_unique_local(),
        Err(_) => host.eq_ignore_ascii_case("localhost"),
    }
}

/// The models typed, separated by commas, spaces or lines.
pub fn models(typed: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    typed
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|name| !name.is_empty() && seen.insert(*name))
        .map(str::to_owned)
        .collect()
}

/// The chat models in the router's answer about what the provider offers.
pub(super) fn offered(answer: &Value) -> Vec<String> {
    // Those for other work, by how the providers name them.
    const OTHER: [&str; 13] = [
        "embed",
        "whisper",
        "tts",
        "dall-e",
        "moderation",
        "audio",
        "realtime",
        "image",
        "transcribe",
        "sora",
        "babbage",
        "davinci",
        "rerank",
    ];
    answer["models"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|model| model["id"].as_str().or_else(|| model.as_str()))
        .filter(|id| !OTHER.iter().any(|other| id.contains(other)))
        .take(MOST)
        .map(str::to_owned)
        .collect()
}

/// The question that has the router list the provider's models.
pub(super) fn discovery(address: &str, key: &str) -> Value {
    with_key(json!({ "baseUrl": address }), key)
}

/// The registration of the provider with its models.
pub(super) fn registration(address: &str, name: &str, key: &str, models: &[String]) -> Value {
    let models: Vec<Value> = models.iter().map(|m| json!({ "model": m })).collect();
    let mut body = json!({ "baseUrl": address, "models": models });
    if !name.trim().is_empty() {
        body["label"] = json!(name.trim());
        body["groupLabel"] = json!(name.trim());
    }
    with_key(body, key)
}

fn with_key(mut body: Value, key: &str) -> Value {
    if !key.trim().is_empty() {
        body["apiKey"] = json!(key.trim());
    }
    body
}

#[cfg(test)]
mod tests {
    use super::{BadAddress, KNOWN, address, models, offered, registration};
    use serde_json::json;

    #[test]
    fn a_key_is_only_sent_encrypted_or_nearby() {
        for (_, known, _) in KNOWN {
            assert_eq!(address(known).as_deref(), Ok(known));
        }
        for (typed, taken) in [
            (
                " https://api.contoso.example/v1/ ",
                "https://api.contoso.example/v1",
            ),
            (
                "https://api.contoso.example/v1/chat/completions",
                "https://api.contoso.example/v1",
            ),
            ("http://localhost:8080/v1", "http://localhost:8080/v1"),
            ("http://192.168.1.20:1234/v1", "http://192.168.1.20:1234/v1"),
            ("http://[::1]:1234", "http://[::1]:1234"),
        ] {
            assert_eq!(address(typed).as_deref(), Ok(taken));
        }
        for typed in [
            "",
            "api.contoso.example",
            "https://",
            "https://a@b",
            "https://a b",
        ] {
            assert_eq!(address(typed), Err(BadAddress::Form), "{typed}");
        }
        for typed in [
            "http://api.contoso.example/v1",
            "http://localhost.contoso.example",
            "http://203.0.113.5",
        ] {
            assert_eq!(address(typed), Err(BadAddress::Unencrypted), "{typed}");
        }
    }

    #[test]
    fn models_are_typed_or_offered() {
        assert_eq!(models("a, b\na  c,"), ["a", "b", "c"]);
        let answer = json!({"models": [
            {"id": "gpt-x"}, {"id": "text-embedding-x"}, "plain", {"name": "no id"}
        ]});
        assert_eq!(offered(&answer), ["gpt-x", "plain"]);
        assert!(offered(&json!({})).is_empty());
    }

    #[test]
    fn a_registration_leaves_out_what_was_not_given() {
        let body = registration("https://a.example/v1", " ", "", &["m".into()]);
        assert_eq!(
            body,
            json!({"baseUrl": "https://a.example/v1", "models": [{"model": "m"}]})
        );
        let body = registration("https://a.example/v1", "A", " k ", &["m".into()]);
        assert_eq!(
            (&body["apiKey"], &body["label"]),
            (&json!("k"), &json!("A"))
        );
    }
}
