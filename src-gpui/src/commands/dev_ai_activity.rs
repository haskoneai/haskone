//! The Intelligence page's activity, read on this computer without administrator
//! rights: which programs are connected to AI services
//! (`haskone_core::ai_services`), when coding agents worked and where
//! (`ai_sessions`) and what went through the AI router (`ai_usage`). None
//! of it holds a prompt or an answer. A look reads files and asks the
//! router, so it runs on a thread of its own while the page polls; each
//! poll returns the last result at once.
//!
//! And the pause of all AI: the stack's AI servers (`ai_pause`) and AI
//! access together.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

use haskone_core::stack::Stack;
use haskone_core::{ai_pause, ai_services, ai_sessions, ai_tokens, ai_usage};

use crate::dev_page::{DevAiActivity, DevAiSession, DevAiTalk, DevAiTokens, DevAiUse};
use crate::native_runtime::Host;

/// How long the connections and sessions of a look stand.
const FRESH: Duration = Duration::from_secs(10);
/// The router's figures: each reading signs in to it.
const USAGE_FRESH: Duration = Duration::from_secs(60);
/// How far back sessions are listed; the router counts the same days.
const WITHIN: Duration = Duration::from_secs(7 * 24 * 3600);

struct Looks {
    last: Option<DevAiActivity>,
    started: Option<Instant>,
    usage_read: Option<Instant>,
    running: bool,
}

static LOOKS: Mutex<Looks> = Mutex::new(Looks {
    last: None,
    started: None,
    usage_read: None,
    running: false,
});

/// How far each session file has been counted.
static TOKENS: Mutex<Option<ai_tokens::Tallies>> = Mutex::new(None);

/// The last look's result, none before the first has finished; starts
/// another in the background when it is stale.
pub fn dev_ai_activity(host: &Host) -> Result<Option<DevAiActivity>, String> {
    let root = super::dev_stack::root(host)?;
    let mut looks = LOOKS.lock().unwrap_or_else(|e| e.into_inner());
    let stale = looks.started.is_none_or(|at| at.elapsed() >= FRESH);
    if stale && !looks.running {
        looks.running = true;
        looks.started = Some(Instant::now());
        let before = looks.last.as_ref().and_then(|a| a.usage.clone());
        let usage_due = looks
            .usage_read
            .is_none_or(|at| at.elapsed() >= USAGE_FRESH);
        let spawned = std::thread::Builder::new()
            .name("ai-activity".into())
            .spawn(move || {
                let usage = if usage_due { usage(&root) } else { before };
                let found = DevAiActivity {
                    talks: talks(),
                    sessions: sessions(),
                    usage,
                };
                let mut looks = LOOKS.lock().unwrap_or_else(|e| e.into_inner());
                // One that did not answer is asked again at the next look.
                if usage_due && found.usage.is_some() {
                    looks.usage_read = Some(Instant::now());
                }
                looks.last = Some(found);
                looks.running = false;
            });
        if spawned.is_err() {
            looks.running = false;
        }
    }
    Ok(looks.last.clone())
}

fn talks() -> Vec<DevAiTalk> {
    let connections: Vec<(u32, String)> = super::list_connections()
        .into_iter()
        .filter(|c| c.state == Some("established"))
        .filter_map(|c| Some((c.pid, c.remote_address?)))
        .collect();
    let addresses: Vec<_> = ai_services::SERVICES
        .iter()
        .flat_map(|service| {
            haskone_platform::cached_addresses(service.host)
                .into_iter()
                .map(|address| (*service, address.to_string()))
        })
        .collect();
    ai_services::talks(&connections, &addresses)
        .into_iter()
        .map(|talk| DevAiTalk {
            pid: talk.pid,
            service: talk.service.name.to_owned(),
            logo: talk.service.logo.map(str::to_owned),
            connections: talk.connections,
        })
        .collect()
}

fn sessions() -> Vec<DevAiSession> {
    let Some(home) = std::env::var_os("USERPROFILE").map(PathBuf::from) else {
        return Vec::new();
    };
    let now = SystemTime::now();
    let since = (now - WITHIN)
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64);
    let mut tallies = TOKENS.lock().unwrap_or_else(|e| e.into_inner());
    let tallies = tallies.get_or_insert_with(ai_tokens::Tallies::default);
    let mut budget = ai_tokens::LOOK;
    ai_sessions::recent(&home, now, WITHIN)
        .into_iter()
        .map(|session| {
            let used = tallies.session(&session.file, since, &mut budget);
            DevAiSession {
                agent: session.agent.to_owned(),
                project: session.project,
                model: session.model,
                started: session.started,
                last: session.last,
                tokens: used.map(|used| tokens(used.all)),
                tokens_lately: used.map(|used| tokens(used.lately)),
            }
        })
        .collect()
}

fn tokens(used: ai_tokens::Tokens) -> DevAiTokens {
    DevAiTokens {
        input: used.input,
        output: used.output,
        cached: used.cached,
        answers: used.answers,
    }
}

fn usage(root: &std::path::Path) -> Option<Vec<DevAiUse>> {
    let port = Stack::load(root).ok()?.freellmapi_port()?;
    let used = ai_usage::week(port)?;
    Some(
        used.into_iter()
            .map(|used| DevAiUse {
                model: used.model,
                provider: used.provider,
                requests: used.requests,
                input_tokens: used.input_tokens,
                output_tokens: used.output_tokens,
            })
            .collect(),
    )
}

/// Pauses all AI (`on`) or brings back what the pause turned off: a
/// running stack stops or starts its AI servers by the marker, and AI
/// access follows. Programs the user started themselves are not touched.
pub fn dev_ai_pause(host: &Host, on: bool) -> Result<String, String> {
    let data = super::dev_stack::root(host)?.join("data");
    if on {
        let access = host.settings().get().ai_access;
        ai_pause::begin(&data, ai_pause::Paused { access })?;
        if access {
            super::set_ai_access(host, false)?;
        }
        return Ok(argus_core::tr!("stack.ai.pauseDone"));
    }
    if ai_pause::end(&data)?.access {
        super::set_ai_access(host, true)?;
    }
    Ok(argus_core::tr!("stack.ai.resumeDone"))
}
