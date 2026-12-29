//! Puts the models that run on this computer behind the product's AI
//! router, so one address (the router's) serves cloud providers and local
//! models: llama.cpp is registered in the router as a custom
//! OpenAI-compatible endpoint (FreeLLMAPI's `POST /api/keys/custom`).
//!
//! llama.cpp lists every downloaded model, so the router gets them all
//! under their own names; it is linked again after each download, and the
//! router's own model sync adds any it missed. A router endpoint needs at
//! least one model, so llama.cpp without models is linked after its first.
//!
//! Registering again is harmless (the router counts it as already
//! registered). A marker in the stack's `data/` folder remembers which ports
//! were linked, so the Localhost page can show the runner inside the router's
//! card without asking the router (which needs a sign-in).

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::ai::{self, Answer};

/// The marker's file name in the stack's `data/` folder.
pub const FILE: &str = "ai-link.json";

/// The gateway id (`crate::ai::Gateway::id`) of the runner linked.
pub const ENGINE: &str = crate::llamacpp::ID;

/// One runner linked behind the router, and the ports between.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    /// `llamacpp`; empty in the first marker (2026-12-24), whose runner
    /// haskone no longer runs.
    #[serde(default)]
    pub id: String,
    pub router: u16,
    pub hub: u16,
}

fn marker(data: &Path) -> PathBuf {
    data.join(FILE)
}

/// The links recorded: a list, or the first marker's single link.
fn read(data: &Path) -> Vec<Link> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Marker {
        List(Vec<Link>),
        One(Link),
    }
    match fs::read_to_string(marker(data))
        .ok()
        .and_then(|text| serde_json::from_str::<Marker>(&text).ok())
    {
        Some(Marker::List(links)) => links,
        Some(Marker::One(link)) => vec![link],
        None => Vec::new(),
    }
}

fn record(data: &Path, link: Link) -> Result<(), String> {
    let mut links = read(data);
    links.retain(|l| l.id != link.id);
    links.push(link);
    fs::create_dir_all(data).map_err(|e| format!("cannot write {FILE}: {}", e.kind()))?;
    let text = serde_json::to_string(&links).unwrap_or_default();
    fs::write(marker(data), text).map_err(|e| format!("cannot write {FILE}: {}", e.kind()))
}

/// Whether the runner `id` on `hub` was linked to the router on `router`.
pub fn linked(data: &Path, id: &str, router: u16, hub: u16) -> bool {
    read(data)
        .iter()
        .any(|l| l.id == id && l.router == router && l.hub == hub)
}

/// A registration: the endpoint's address, its label, and its models with
/// the names the router's dashboard shows.
fn endpoint_request(base: &str, label: &str, models: &[(String, String)]) -> String {
    let models: Vec<_> = models
        .iter()
        .map(|(model, shown)| json!({ "model": model, "displayName": shown }))
        .collect();
    json!({ "baseUrl": base, "label": label, "models": models }).to_string()
}

/// Sends a registration to the router on `router`.
fn register(router: u16, body: &str) -> Result<(), String> {
    let answer = crate::ai_connect::with_session(router, |token| {
        ai::send(router, "POST", "/api/keys/custom", Some(token), Some(body))
    })?
    .ok_or("the AI router did not answer the registration")?;
    if !accepted(&answer) {
        return Err(format!(
            "the AI router refused the registration (HTTP {})",
            answer.status
        ));
    }
    Ok(())
}

/// Whether the router took the registration: created, or there already.
fn accepted(answer: &Answer) -> bool {
    matches!(answer.status, 200 | 201)
}

/// Registers llama.cpp on `port` in the router on `router` with every model
/// it has downloaded, and records the link. With none yet there is nothing
/// to register: `Ok(false)`. Errors are short sentences without the router's
/// own text (it can hold addresses).
pub fn link_engine(data: &Path, router: u16, port: u16) -> Result<bool, String> {
    let models =
        crate::llamacpp::models(port).ok_or("llama.cpp does not answer; start the local server")?;
    let models: Vec<(String, String)> = models
        .into_iter()
        .filter(crate::llamacpp::Model::ready)
        .map(|m| (m.name.clone(), m.name))
        .collect();
    if models.is_empty() {
        return Ok(false);
    }
    let label = "llama.cpp (this computer)";
    register(
        router,
        &endpoint_request(&crate::llamacpp::api(port), label, &models),
    )?;
    record(
        data,
        Link {
            id: ENGINE.to_owned(),
            router,
            hub: port,
        },
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::{ENGINE, Link, accepted, endpoint_request, linked, record};
    use crate::ai::Answer;
    use std::fs;

    #[test]
    fn created_and_already_there_both_count() {
        let at = |status| Answer {
            status,
            body: String::new(),
        };
        assert!(accepted(&at(201)));
        assert!(accepted(&at(200)));
        assert!(!accepted(&at(400)));
        assert!(!accepted(&at(401)));
    }

    #[test]
    fn the_marker_holds_only_for_the_runners_and_ports_linked() {
        let data = std::env::temp_dir().join(format!("haskone-ai-link-{}", std::process::id()));
        let _ = fs::remove_dir_all(&data);
        assert!(!linked(&data, ENGINE, 31415, 31416));
        // The first marker: one link, without an id.
        fs::create_dir_all(&data).unwrap();
        fs::write(data.join(super::FILE), r#"{"router":31415,"hub":1420}"#).unwrap();
        assert!(!linked(&data, ENGINE, 31415, 1420));
        // llama.cpp added after it, and linked again with nothing doubled.
        let engine = Link {
            id: ENGINE.into(),
            router: 31415,
            hub: 31416,
        };
        record(&data, engine.clone()).unwrap();
        record(&data, engine).unwrap();
        assert!(linked(&data, ENGINE, 31415, 31416));
        assert!(!linked(&data, ENGINE, 31415, 31417));
        let text = fs::read_to_string(data.join(super::FILE)).unwrap();
        assert_eq!(text.matches("llamacpp").count(), 1);
        let _ = fs::remove_dir_all(&data);
    }

    #[test]
    fn the_engine_is_registered_with_each_model_by_its_own_name() {
        let name = "bartowski/Llama-3.2-1B-Instruct-GGUF:Q4_K_M".to_owned();
        let models = [(name.clone(), name.clone())];
        let body: serde_json::Value = serde_json::from_str(&endpoint_request(
            "http://127.0.0.1:31416/v1",
            "llama.cpp",
            &models,
        ))
        .unwrap();
        assert_eq!(body["models"][0]["model"], name.as_str());
    }
}
