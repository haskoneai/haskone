//! Connecting an installed AI tool to the product's AI router (the
//! catalog's FreeLLMAPI), at the user's request from the Localhost page:
//! the tool's own settings file gets the router's address, its unified key
//! and the model `auto`, and disconnecting puts back what was there.
//!
//! Each tool keeps its settings in its own format, edited in place so the
//! user's other settings, order and comments stay as they are:
//! - Claude Code: `~/.claude/settings.json`, `env` (the Anthropic API, which
//!   the router serves at `/v1/messages`);
//! - Codex CLI: `~/.codex/config.toml`, a `[model_providers.haskone]`
//!   table on the Responses API and `model_provider`;
//! - OpenCode: `~/.config/opencode/opencode.json`, a `provider.haskone`
//!   entry and `model`;
//! - Aider: `~/.aider.conf.yml`, a marked block.
//!
//! The values a connection replaced are kept in a small file (the caller's
//! choice of place) so disconnecting restores them; without it, the keys a
//! connection writes are removed. A settings file that does not parse is
//! never rewritten.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

/// The model every connection asks for: the router picks one by its own
/// routing (FreeLLMAPI's `auto`).
pub const MODEL: &str = "auto";

/// The provider id written into the tools' settings.
/// The brand's program name (`haskone`).
const PROVIDER: &str = haskone_brand::stem!();
/// The ids under earlier product names (Yankhara until 2026-12-24, and
/// haskone for a brand built from it): a tool connected then still counts
/// as connected, and disconnecting removes it.
const EARLIER_PROVIDER: &str = "yankhara";
const PROVIDERS: [&str; 3] = [PROVIDER, EARLIER_PROVIDER, "haskone"];

/// The tools haskone can connect, by `ai_tools` id.
pub const TOOLS: [&str; 4] = ["claude-code", "codex", "opencode", "aider"];

pub fn connectable(id: &str) -> bool {
    TOOLS.contains(&id)
}

/// The settings file a tool's connection is written to.
pub fn settings_file(home: &Path, id: &str) -> Option<PathBuf> {
    Some(match id {
        "claude-code" => home.join(".claude").join("settings.json"),
        "codex" => home.join(".codex").join("config.toml"),
        "opencode" => home.join(".config").join("opencode").join("opencode.json"),
        "aider" => home.join(".aider.conf.yml"),
        _ => return None,
    })
}

/// Whether the tool's settings point at the router on `port`.
pub fn connected(home: &Path, id: &str, port: u16) -> bool {
    let Some(file) = settings_file(home, id) else {
        return false;
    };
    let Ok(text) = fs::read_to_string(&file) else {
        return false;
    };
    let base = format!("http://127.0.0.1:{port}");
    match id {
        "claude-code" => serde_json::from_str::<Value>(&text).is_ok_and(|v| {
            v.pointer("/env/ANTHROPIC_BASE_URL")
                .and_then(Value::as_str)
                .is_some_and(|url| url.trim_end_matches('/') == base)
        }),
        "codex" => text.parse::<toml_edit::DocumentMut>().is_ok_and(|doc| {
            doc.get("model_provider")
                .and_then(|v| v.as_str())
                .filter(|id| PROVIDERS.contains(id))
                .and_then(|id| doc.get("model_providers")?.get(id)?.get("base_url"))
                .and_then(|v| v.as_str())
                == Some(format!("{base}/v1").as_str())
        }),
        "opencode" => serde_json::from_str::<Value>(&text).is_ok_and(|v| {
            PROVIDERS.iter().any(|id| {
                v.pointer(&format!("/provider/{id}/options/baseURL"))
                    .and_then(Value::as_str)
                    == Some(format!("{base}/v1").as_str())
            })
        }),
        "aider" => aider_block(&text).is_some_and(|(start, end)| {
            text[start..end].contains(&format!("openai-api-base: {base}/v1"))
        }),
        _ => false,
    }
}

/// The values a connection replaced, by tool and key; `null` for a key
/// that was not set.
type Saved = Map<String, Value>;

fn read_saved(state: &Path) -> Saved {
    fs::read_to_string(state)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write_saved(state: &Path, saved: &Saved) -> Result<(), String> {
    if let Some(dir) = state.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(saved).unwrap_or_default();
    fs::write(state, text).map_err(|e| format!("cannot write {}: {e}", state.display()))
}

/// Points the tool at the router on `port` with its unified `key`. `state`
/// keeps what this replaced.
pub fn connect(home: &Path, id: &str, port: u16, key: &str, state: &Path) -> Result<(), String> {
    let file = settings_file(home, id).ok_or("this tool cannot be connected")?;
    let text = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("cannot read {}: {e}", file.display())),
    };
    let base = format!("http://127.0.0.1:{port}");
    let mut saved = read_saved(state);
    // A connection made again keeps the values from before the first one.
    let had = saved.get(id).cloned();
    let (updated, replaced) = match id {
        "claude-code" => connect_claude(&text, &base, key)?,
        "codex" => connect_codex(&text, &base, key)?,
        "opencode" => connect_opencode(&text, &base, key)?,
        "aider" => (connect_aider(&text, &base, key)?, Map::new()),
        _ => return Err("this tool cannot be connected".into()),
    };
    saved.insert(id.to_owned(), had.unwrap_or(Value::Object(replaced)));
    write_saved(state, &saved)?;
    write_file(&file, &updated)
}

/// Puts back what [`connect`] replaced, or removes what it wrote.
pub fn disconnect(home: &Path, id: &str, state: &Path) -> Result<(), String> {
    let file = settings_file(home, id).ok_or("this tool cannot be connected")?;
    let Ok(text) = fs::read_to_string(&file) else {
        return Ok(());
    };
    let mut saved = read_saved(state);
    let before = match saved.shift_remove(id) {
        Some(Value::Object(before)) => before,
        _ => Map::new(),
    };
    let updated = match id {
        "claude-code" => disconnect_claude(&text, &before)?,
        "codex" => disconnect_codex(&text, &before)?,
        "opencode" => disconnect_opencode(&text, &before)?,
        "aider" => disconnect_aider(&text),
        _ => return Err("this tool cannot be connected".into()),
    };
    write_file(&file, &updated)?;
    write_saved(state, &saved)
}

fn write_file(file: &Path, text: &str) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    fs::write(file, text).map_err(|e| format!("cannot write {}: {e}", file.display()))
}

/// The JSON settings as an object; an empty file is an empty object.
fn json_object(text: &str, what: &str) -> Result<Map<String, Value>, String> {
    if text.trim().is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str(text) {
        Ok(Value::Object(map)) => Ok(map),
        _ => Err(format!(
            "{what} is not plain JSON (comments are not supported), so it was left as it is"
        )),
    }
}

fn pretty(map: Map<String, Value>) -> String {
    let mut text = serde_json::to_string_pretty(&Value::Object(map)).unwrap_or_default();
    text.push('\n');
    text
}

const CLAUDE_ENV: [&str; 6] = [
    "ANTHROPIC_BASE_URL",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_MODEL",
    "ANTHROPIC_DEFAULT_OPUS_MODEL",
    "ANTHROPIC_DEFAULT_SONNET_MODEL",
    "ANTHROPIC_DEFAULT_HAIKU_MODEL",
];

fn connect_claude(text: &str, base: &str, key: &str) -> Result<(String, Saved), String> {
    let mut root = json_object(text, "Claude Code's settings.json")?;
    let env = root
        .entry("env")
        .or_insert_with(|| Value::Object(Map::new()));
    let Value::Object(env) = env else {
        return Err("Claude Code's settings.json has an env that is not an object".into());
    };
    let mut replaced = Map::new();
    for name in CLAUDE_ENV {
        let value = match name {
            "ANTHROPIC_BASE_URL" => base,
            "ANTHROPIC_AUTH_TOKEN" => key,
            _ => MODEL,
        };
        let old = env.insert(name.to_owned(), json!(value));
        replaced.insert(name.to_owned(), old.unwrap_or(Value::Null));
    }
    Ok((pretty(root), replaced))
}

fn disconnect_claude(text: &str, before: &Saved) -> Result<String, String> {
    let mut root = json_object(text, "Claude Code's settings.json")?;
    if let Some(Value::Object(env)) = root.get_mut("env") {
        for name in CLAUDE_ENV {
            match before.get(name) {
                Some(old) if !old.is_null() => {
                    env.insert(name.to_owned(), old.clone());
                }
                _ => {
                    env.shift_remove(name);
                }
            }
        }
        if env.is_empty() {
            root.shift_remove("env");
        }
    }
    Ok(pretty(root))
}

fn toml_doc(text: &str) -> Result<toml_edit::DocumentMut, String> {
    text.parse()
        .map_err(|_| "Codex's config.toml does not parse, so it was left as it is".to_owned())
}

fn connect_codex(text: &str, base: &str, key: &str) -> Result<(String, Saved), String> {
    use toml_edit::{Item, Table, value};
    let mut doc = toml_doc(text)?;
    let mut replaced = Map::new();
    for name in ["model_provider", "model"] {
        let old = doc.get(name).and_then(|v| v.as_str()).map(str::to_owned);
        replaced.insert(name.to_owned(), old.map_or(Value::Null, Value::String));
    }
    doc["model_provider"] = value(PROVIDER);
    doc["model"] = value(MODEL);
    if !doc.contains_table("model_providers") {
        let mut providers = Table::new();
        providers.set_implicit(true);
        doc["model_providers"] = Item::Table(providers);
    }
    let mut provider = Table::new();
    provider["name"] = value(crate::catalog::ai_router_name());
    provider["base_url"] = value(format!("{base}/v1"));
    provider["wire_api"] = value("responses");
    provider["experimental_bearer_token"] = value(key);
    doc["model_providers"][PROVIDER] = Item::Table(provider);
    Ok((doc.to_string(), replaced))
}

fn disconnect_codex(text: &str, before: &Saved) -> Result<String, String> {
    use toml_edit::value;
    let mut doc = toml_doc(text)?;
    if let Some(providers) = doc
        .get_mut("model_providers")
        .and_then(|t| t.as_table_like_mut())
    {
        for id in PROVIDERS {
            providers.remove(id);
        }
        if providers.is_empty() {
            doc.remove("model_providers");
        }
    }
    for name in ["model_provider", "model"] {
        match before.get(name).and_then(Value::as_str) {
            Some(old) => doc[name] = value(old),
            None => {
                doc.remove(name);
            }
        }
    }
    Ok(doc.to_string())
}

fn connect_opencode(text: &str, base: &str, key: &str) -> Result<(String, Saved), String> {
    let mut root = json_object(text, "OpenCode's opencode.json")?;
    if root.is_empty() {
        root.insert("$schema".into(), json!("https://opencode.ai/config.json"));
    }
    let mut replaced = Map::new();
    replaced.insert(
        "model".into(),
        root.get("model").cloned().unwrap_or(Value::Null),
    );
    let providers = root
        .entry("provider")
        .or_insert_with(|| Value::Object(Map::new()));
    let Value::Object(providers) = providers else {
        return Err("OpenCode's opencode.json has a provider that is not an object".into());
    };
    providers.insert(
        PROVIDER.into(),
        json!({
            "npm": "@ai-sdk/openai-compatible",
            "name": crate::catalog::ai_router_name(),
            "options": { "baseURL": format!("{base}/v1"), "apiKey": key },
            "models": { MODEL: { "name": "Auto" } }
        }),
    );
    root.insert("model".into(), json!(format!("{PROVIDER}/{MODEL}")));
    Ok((pretty(root), replaced))
}

fn disconnect_opencode(text: &str, before: &Saved) -> Result<String, String> {
    let mut root = json_object(text, "OpenCode's opencode.json")?;
    if let Some(Value::Object(providers)) = root.get_mut("provider") {
        for id in PROVIDERS {
            providers.shift_remove(id);
        }
        if providers.is_empty() {
            root.shift_remove("provider");
        }
    }
    match before.get("model") {
        Some(old) if !old.is_null() => {
            root.insert("model".into(), old.clone());
        }
        _ => {
            root.shift_remove("model");
        }
    }
    Ok(pretty(root))
}

const AIDER_BEGIN: &str = concat!(
    "# >>> ",
    haskone_brand::product!(),
    " AI: written by ",
    haskone_brand::product!(),
    ", removed when you disconnect"
);
const AIDER_END: &str = concat!("# <<< ", haskone_brand::product!(), " AI");
const AIDER_KEYS: [&str; 3] = ["openai-api-base:", "openai-api-key:", "model:"];

/// The block's markers before the product was renamed (2026-12-24).
const EARLIER_AIDER: (&str, &str) = (
    "# >>> Yankhara AI: written by Yankhara, removed when you disconnect",
    "# <<< Yankhara AI",
);

/// The byte range of the marked block (under the current markers or the
/// earlier ones), end marker and its line break included.
fn aider_block(text: &str) -> Option<(usize, usize)> {
    [(AIDER_BEGIN, AIDER_END), EARLIER_AIDER]
        .into_iter()
        .find_map(|(begin, end)| marked(text, begin, end))
}

fn marked(text: &str, begin: &str, end_marker: &str) -> Option<(usize, usize)> {
    let start = text.find(begin)?;
    let end_at = start + text[start..].find(end_marker)?;
    let mut end = end_at + end_marker.len();
    if text[end..].starts_with("\r\n") {
        end += 2;
    } else if text[end..].starts_with('\n') {
        end += 1;
    }
    Some((start, end))
}

fn connect_aider(text: &str, base: &str, key: &str) -> Result<String, String> {
    let rest = disconnect_aider(text);
    // YAML refuses a key given twice: the user's own wins, untouched.
    if let Some(line) = rest
        .lines()
        .find(|line| AIDER_KEYS.iter().any(|k| line.trim_start().starts_with(k)))
    {
        let key = line.split(':').next().unwrap_or("").trim();
        return Err(format!(
            ".aider.conf.yml already sets {key}; remove it there to connect"
        ));
    }
    let mut out = rest;
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&format!(
        "{AIDER_BEGIN}\nopenai-api-base: {base}/v1\nopenai-api-key: {key}\nmodel: openai/{MODEL}\n{AIDER_END}\n"
    ));
    Ok(out)
}

fn disconnect_aider(text: &str) -> String {
    match aider_block(text) {
        Some((start, end)) => format!("{}{}", &text[..start], &text[end..]),
        None => text.to_owned(),
    }
}

/// Runs `work` with a session of the router on `port`, through the
/// sign-in its desktop build offers on this computer only
/// (`/api/auth/desktop-session`): made for the work and closed after it.
pub fn with_session<T>(port: u16, work: impl FnOnce(&str) -> T) -> Result<T, String> {
    use crate::ai::send;
    let session = send(port, "POST", "/api/auth/desktop-session", None, Some("{}"))
        .ok_or_else(unreachable)?;
    if session.status != 200 {
        return Err(format!(
            "the AI router refused to sign in (HTTP {})",
            session.status
        ));
    }
    let token = serde_json::from_str::<Value>(&session.body)
        .ok()
        .and_then(|v| v.get("token")?.as_str().map(str::to_owned))
        .ok_or("the AI router gave no session")?;
    let done = work(&token);
    let _ = send(port, "POST", "/api/auth/logout", Some(&token), Some("{}"));
    Ok(done)
}

pub(crate) fn unreachable() -> String {
    "the AI router does not answer; start the local server".to_owned()
}

/// The router's unified API key, read through a session (`with_session`).
pub fn unified_key(port: u16) -> Result<String, String> {
    let answer = with_session(port, |token| {
        crate::ai::send(port, "GET", "/api/settings/api-key", Some(token), None)
    })?;
    let answer = answer.ok_or_else(unreachable)?;
    serde_json::from_str::<Value>(&answer.body)
        .ok()
        .filter(|_| answer.status == 200)
        .and_then(|v| v.get("apiKey")?.as_str().map(str::to_owned))
        .filter(|key| !key.is_empty())
        .ok_or_else(|| format!("the AI router gave no key (HTTP {})", answer.status))
}

#[cfg(test)]
mod tests {
    use super::{connect, connected, disconnect, settings_file};
    use std::fs;
    use std::path::PathBuf;

    fn scratch(name: &str) -> PathBuf {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/tmp/ai-connect-tests")
            .join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    const KEY: &str = "freellmapi-0123456789abcdef";

    fn round_trip(id: &str, original: &str) -> (String, String) {
        let home = scratch(id);
        let state = home.join("state.json");
        let file = settings_file(&home, id).unwrap();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, original).unwrap();
        assert!(!connected(&home, id, 31415));
        connect(&home, id, 31415, KEY, &state).unwrap();
        assert!(connected(&home, id, 31415));
        assert!(!connected(&home, id, 31416));
        // Connecting again keeps the values from before the first time.
        connect(&home, id, 31415, KEY, &state).unwrap();
        let on = fs::read_to_string(&file).unwrap();
        disconnect(&home, id, &state).unwrap();
        assert!(!connected(&home, id, 31415));
        (on, fs::read_to_string(&file).unwrap())
    }

    #[test]
    fn claude_code_gets_the_router_and_its_own_values_back() {
        let original = "{\n  \"model\": \"opus\",\n  \"env\": {\n    \"ANTHROPIC_MODEL\": \"claude-x\",\n    \"OTHER\": \"1\"\n  }\n}\n";
        let (on, off) = round_trip("claude-code", original);
        assert!(on.contains("\"ANTHROPIC_BASE_URL\": \"http://127.0.0.1:31415\""));
        assert!(on.contains(KEY));
        assert!(on.contains("\"ANTHROPIC_MODEL\": \"auto\""));
        // The user's key order stays: model before env.
        assert!(on.find("\"model\"").unwrap() < on.find("\"env\"").unwrap());
        assert_eq!(off, original);
    }

    #[test]
    fn codex_gets_a_provider_and_its_choice_back() {
        let original = "# my settings\nmodel = \"gpt-5\"\n\n[tui]\nnotifications = true\n";
        let (on, off) = round_trip("codex", original);
        assert!(on.contains("model_provider = \"haskone\""));
        assert!(on.contains("[model_providers.haskone]"));
        assert!(on.contains("base_url = \"http://127.0.0.1:31415/v1\""));
        assert!(on.contains("wire_api = \"responses\""));
        let parsed: toml_edit::DocumentMut = off.parse().unwrap();
        assert_eq!(parsed["model"].as_str(), Some("gpt-5"));
        assert!(parsed.get("model_provider").is_none());
        assert!(parsed.get("model_providers").is_none());
        assert!(off.contains("# my settings") && off.contains("notifications = true"));
    }

    #[test]
    fn opencode_gets_a_provider_and_loses_it_again() {
        let original = "{\n  \"theme\": \"dark\"\n}\n";
        let (on, off) = round_trip("opencode", original);
        assert!(on.contains("\"model\": \"haskone/auto\""));
        assert!(on.contains("@ai-sdk/openai-compatible"));
        assert_eq!(off, original);
    }

    #[test]
    fn aider_gets_a_marked_block_and_refuses_to_double_a_key() {
        let original = "dark-mode: true\n";
        let (on, off) = round_trip("aider", original);
        assert!(on.contains("openai-api-base: http://127.0.0.1:31415/v1"));
        assert!(on.contains("model: openai/auto"));
        assert_eq!(off, original);
        let home = scratch("aider-own-model");
        fs::write(home.join(".aider.conf.yml"), "model: gpt-4o\n").unwrap();
        let refused = connect(&home, "aider", 31415, KEY, &home.join("s.json"));
        assert!(refused.unwrap_err().contains("model"));
    }

    #[test]
    fn a_settings_file_that_does_not_parse_is_left_alone() {
        let home = scratch("broken");
        let file = settings_file(&home, "claude-code").unwrap();
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "{ // comment\n}").unwrap();
        assert!(connect(&home, "claude-code", 31415, KEY, &home.join("s.json")).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "{ // comment\n}");
    }

    /// Live check against a running router; `HASKONE_LIVE_AI_PORT` names
    /// its port. Run with `--ignored`.
    #[test]
    #[ignore]
    fn live_router_gives_its_key_and_a_connected_tool_reaches_it() {
        let port: u16 = std::env::var("HASKONE_LIVE_AI_PORT")
            .unwrap()
            .parse()
            .unwrap();
        let key = super::unified_key(port).unwrap();
        // Keys made before the launcher named them keep the server's prefix.
        let ours = crate::freellmapi::key_prefix();
        assert!(key.starts_with("freellmapi-") || key.starts_with(&ours));
        let home = scratch("live");
        let state = home.join("s.json");
        connect(&home, "codex", port, &key, &state).unwrap();
        assert!(connected(&home, "codex", port));
        // The key the tool now carries opens the API.
        let models = crate::ai::send(port, "GET", "/v1/models", Some(&key), None).unwrap();
        assert_eq!(models.status, 200);
        let refused = crate::ai::send(port, "GET", "/v1/models", Some("wrong"), None).unwrap();
        assert_eq!(refused.status, 401);
    }

    #[test]
    fn a_missing_file_is_created_and_removed_to_empty() {
        let home = scratch("new");
        let state = home.join("s.json");
        connect(&home, "opencode", 31415, KEY, &state).unwrap();
        assert!(connected(&home, "opencode", 31415));
        disconnect(&home, "opencode", &state).unwrap();
        let left = fs::read_to_string(settings_file(&home, "opencode").unwrap()).unwrap();
        assert!(!left.contains("haskone"));
    }

    #[test]
    fn a_connection_from_before_the_rename_counts_and_disconnects() {
        let home = scratch("earlier");
        let state = home.join("s.json");
        let codex = settings_file(&home, "codex").unwrap();
        fs::create_dir_all(codex.parent().unwrap()).unwrap();
        fs::write(
            &codex,
            "model_provider = \"yankhara\"\nmodel = \"auto\"\n\n[model_providers.yankhara]\nbase_url = \"http://127.0.0.1:31415/v1\"\n",
        )
        .unwrap();
        assert!(connected(&home, "codex", 31415));
        disconnect(&home, "codex", &state).unwrap();
        let left = fs::read_to_string(&codex).unwrap();
        assert!(!left.contains("yankhara"), "{left}");
        assert!(!connected(&home, "codex", 31415));

        let aider = settings_file(&home, "aider").unwrap();
        fs::write(
            &aider,
            "dark-mode: true\n# >>> Yankhara AI: written by Yankhara, removed when you disconnect\nopenai-api-base: http://127.0.0.1:31415/v1\n# <<< Yankhara AI\n",
        )
        .unwrap();
        assert!(connected(&home, "aider", 31415));
        disconnect(&home, "aider", &state).unwrap();
        assert_eq!(fs::read_to_string(&aider).unwrap(), "dark-mode: true\n");
    }
}
