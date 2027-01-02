//! The Intelligence page's Models, Keys, Usage and Chat tabs: the AI
//! router's models, providers and keys (`haskone_core::ai_router`), what
//! went through it (`ai_usage::report`), changes to it at the user's
//! request, and a conversation with a model through it (`ai_chat`).
//!
//! Reading takes a dozen requests, so a look runs on a thread of its own
//! while one of those tabs polls, and each poll returns the last result at
//! once. The conversation is saved as it goes, by the router on this
//! computer (`ai_chats`), and never logged; no key reaches the page unmasked
//! except the one the user copies.

use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use haskone_core::ai_chat::{self, Part, Said};
use haskone_core::ai_chats::{self, FoundChats, Message, SavedChat, Unsaved};
use haskone_core::ai_router::{self, RouterChange, RouterLook};
use haskone_core::ai_usage::{self, UsageReport};
use haskone_core::stack::Stack;
use haskone_core::{ai_connect, ai_tools};

use crate::dev_page::{DevAiChat, DevAiRouter, DevAiSaid, DevChatStep};
use crate::native_runtime::Host;

/// How long a look stands before a poll starts another.
const FRESH: Duration = Duration::from_secs(15);

struct Looks {
    router: Option<RouterLook>,
    usage: Option<UsageReport>,
    chats: Vec<SavedChat>,
    failed: bool,
    started: Option<Instant>,
    /// The span of the look under way or done last.
    range: String,
    running: bool,
}

static LOOKS: Mutex<Looks> = Mutex::new(Looks {
    router: None,
    usage: None,
    chats: Vec::new(),
    failed: false,
    started: None,
    range: String::new(),
    running: false,
});

struct Chat {
    held: DevAiChat,
    /// Raised by Stop, Clear and Open: an answer of an earlier turn ends.
    turn: u64,
    slot: Arc<Mutex<Slot>>,
}

/// Where a conversation is saved. Its own lock, so that a save that takes a
/// while holds up neither the page nor another conversation.
#[derive(Default)]
struct Slot {
    id: Option<u64>,
    /// The turn saved last: an answer of an earlier one comes too late.
    turn: u64,
    /// Deleted by the user: nothing brings it back.
    gone: bool,
}

static CHAT: LazyLock<Mutex<Chat>> = LazyLock::new(|| {
    Mutex::new(Chat {
        held: DevAiChat::default(),
        turn: 0,
        slot: Arc::default(),
    })
});

/// The search of the saved chats: what it found, and its number, which a later
/// one raises so that an earlier one ends.
struct Search {
    found: Option<FoundChats>,
    turn: u64,
}

static SEARCH: Mutex<Search> = Mutex::new(Search {
    found: None,
    turn: 0,
});

/// The chats read for it, kept in memory only while something is searched.
static READ: LazyLock<Mutex<ai_chats::Read>> = LazyLock::new(Mutex::default);

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(|e| e.into_inner())
}

fn port(host: &Host) -> Result<u16, String> {
    let root = super::dev_stack::root(host)?;
    Stack::load(&root)
        .ok()
        .and_then(|stack| stack.freellmapi_port())
        .ok_or_else(|| {
            argus_core::tr!(
                "stack.ai.connectNeedsRouter",
                router = haskone_core::catalog::ai_router_name()
            )
        })
}

/// The router as last read and the conversation. `range` is the span of the
/// usage asked for (`ai_usage::RANGES`), empty for the tabs that show none.
pub fn dev_ai_router(host: &Host, range: &str) -> Result<DevAiRouter, String> {
    let Ok(port) = port(host) else {
        return Ok(DevAiRouter::default());
    };
    let mut looks = held(&LOOKS);
    let stale = looks.started.is_none_or(|at| at.elapsed() >= FRESH);
    // Another span is read at once.
    if (stale || (!range.is_empty() && looks.range != range)) && !looks.running {
        looks.running = true;
        looks.started = Some(Instant::now());
        looks.range = range.to_owned();
        let range = range.to_owned();
        let spawned = std::thread::Builder::new()
            .name("ai-router".into())
            .spawn(move || {
                let router = ai_router::look(port).ok();
                let chats = router.as_ref().and_then(|_| ai_chats::list(port).ok());
                let usage = (!range.is_empty() && router.is_some())
                    .then(|| ai_usage::report(port, &range, local_offset()))
                    .flatten();
                let mut looks = held(&LOOKS);
                looks.failed = router.is_none();
                looks.router = router;
                if let Some(chats) = chats {
                    looks.chats = chats;
                }
                if usage.is_some() || looks.failed {
                    looks.usage = usage;
                }
                looks.running = false;
            });
        if spawned.is_err() {
            looks.running = false;
        }
    }
    Ok(DevAiRouter {
        look: looks.router.clone(),
        usage: looks.usage.clone().filter(|u| u.range == range),
        failed: looks.failed,
        chats: looks.chats.clone(),
        found: held(&SEARCH).found.clone(),
        chat: held(&CHAT).held.clone(),
    })
}

/// Local time's distance from UTC in minutes.
fn local_offset() -> i32 {
    use argus_app::automation::format;
    format::local_offset(format::now_ms()) / 60
}

/// Carries out a change to the router; the answer is the notice. A new key
/// for apps goes to the tools that are connected with the one before.
pub fn dev_ai_router_change(host: &Host, change: RouterChange) -> Result<String, String> {
    let port = port(host)?;
    ai_router::change(port, &change)?;
    let said = match &change {
        RouterChange::AddKey { .. } => argus_core::tr!("stack.ai.keys.added"),
        RouterChange::AddEndpoint { .. } => argus_core::tr!("stack.ai.keys.own.added"),
        RouterChange::RemoveKey { .. } => argus_core::tr!("stack.ai.keys.removed"),
        RouterChange::CheckKeys | RouterChange::CheckKey { .. } => {
            argus_core::tr!("stack.ai.keys.checked")
        }
        RouterChange::NewAppKey => {
            reconnect(&super::dev_stack::root(host)?, port)?;
            argus_core::tr!("stack.ai.keys.newDone")
        }
        // The page shows the rest itself.
        _ => String::new(),
    };
    // The page shows the change at once; a look under way read the state
    // before it, so the next poll starts another.
    let router = ai_router::look(port).ok();
    let mut looks = held(&LOOKS);
    if router.is_some() {
        looks.router = router;
    }
    looks.started = None;
    drop(looks);
    Ok(said)
}

fn reconnect(root: &std::path::Path, port: u16) -> Result<(), String> {
    let Some(home) = ai_tools::Places::here().home else {
        return Ok(());
    };
    let key = ai_connect::unified_key(port)?;
    let state = root.join("data").join("ai-connections.json");
    for id in ai_connect::TOOLS {
        if ai_connect::connected(&home, id, port) {
            ai_connect::connect(&home, id, port, &key, &state)?;
        }
    }
    Ok(())
}

/// The key apps use, for the clipboard.
pub fn dev_ai_router_key(host: &Host) -> Result<String, String> {
    ai_connect::unified_key(port(host)?)
}

/// Reads the list of saved chats again.
fn list_chats(port: u16) {
    if let Ok(chats) = ai_chats::list(port) {
        held(&LOOKS).chats = chats;
    }
}

/// Saves `said` where `slot` says. A chat deleted on the dashboard starts
/// again as a new one only when something was `asked` in it since.
fn keep(port: u16, slot: &Arc<Mutex<Slot>>, turn: u64, said: &[Message], asked: bool) {
    let (id, failed) = {
        let mut slot = held(slot);
        if slot.gone || turn < slot.turn {
            return;
        }
        slot.turn = turn;
        let mut done = ai_chats::save(port, slot.id, said);
        if asked && done == Err(Unsaved::Gone) {
            done = ai_chats::save(port, None, said);
        }
        slot.id = done.ok().or(slot.id);
        (slot.id, done == Err(Unsaved::Failed))
    };
    let mut chat = held(&CHAT);
    if Arc::ptr_eq(&chat.slot, slot) {
        chat.held.id = id;
        chat.held.unsaved = failed;
    }
    drop(chat);
    list_chats(port);
}

fn open(port: u16, id: u64) -> Result<(), String> {
    let said = ai_chats::open(port, id)?
        .into_iter()
        .map(|m| DevAiSaid {
            user: m.user,
            text: m.text,
            model: m.model,
            error: String::new(),
        })
        .collect();
    let mut chat = held(&CHAT);
    chat.turn += 1;
    chat.held = DevAiChat {
        said,
        id: Some(id),
        ..DevAiChat::default()
    };
    chat.slot = Arc::new(Mutex::new(Slot {
        id: Some(id),
        ..Slot::default()
    }));
    Ok(())
}

fn clear(chat: &mut Chat) {
    chat.turn += 1;
    chat.held = DevAiChat::default();
    chat.slot = Arc::default();
}

fn remove(port: u16, id: u64) -> Result<(), String> {
    let shown = {
        let mut chat = held(&CHAT);
        (chat.held.id == Some(id)).then(|| {
            let slot = chat.slot.clone();
            clear(&mut chat);
            slot
        })
    };
    if let Some(slot) = shown {
        held(&slot).gone = true;
    }
    ai_chats::remove(port, id)?;
    list_chats(port);
    Ok(())
}

fn find(host: &Host, words: &str) -> Result<(), String> {
    let turn = {
        let mut search = held(&SEARCH);
        search.turn += 1;
        if words.is_empty() {
            search.found = None;
        }
        search.turn
    };
    let latest = || held(&SEARCH).turn == turn;
    // One after the other: a later search goes on with what this one read.
    let mut read = held(&READ);
    if !latest() {
        return Ok(());
    }
    if words.is_empty() {
        *read = ai_chats::Read::new();
        return Ok(());
    }
    let chats = held(&LOOKS).chats.clone();
    let found = ai_chats::find(port(host)?, &chats, words, &mut read, &latest)?;
    let mut search = held(&SEARCH);
    if search.turn == turn {
        search.found = found;
    }
    Ok(())
}

/// Goes on with the conversation, stops the answer, or changes to another.
pub fn dev_ai_chat(host: &Host, step: DevChatStep) -> Result<(), String> {
    match step {
        DevChatStep::Stop => {
            let mut chat = held(&CHAT);
            chat.turn += 1;
            chat.held.running = false;
            Ok(())
        }
        DevChatStep::Clear => {
            clear(&mut held(&CHAT));
            Ok(())
        }
        DevChatStep::Open { id } => open(port(host)?, id),
        DevChatStep::Remove { id } => remove(port(host)?, id),
        DevChatStep::Find { words } => find(host, words.trim()),
        DevChatStep::Send { model, text } => send(port(host)?, model, text),
        DevChatStep::Retry { model } => {
            let port = port(host)?;
            let text = take_last(&mut held(&CHAT).held);
            text.map_or(Ok(()), |text| send(port, model, text))
        }
    }
}

fn send(port: u16, model: String, text: String) -> Result<(), String> {
    let text = text.trim().to_owned();
    if text.is_empty() {
        return Ok(());
    }
    let (turn, said, slot, mut all) = {
        let mut chat = held(&CHAT);
        if chat.held.running {
            return Ok(());
        }
        let said = conversation(&chat.held.said, &text);
        chat.held.said.push(DevAiSaid {
            user: true,
            text,
            ..DevAiSaid::default()
        });
        let all = messages(&chat.held.said);
        chat.held.said.push(DevAiSaid::default());
        chat.held.running = true;
        chat.turn += 1;
        (chat.turn, said, chat.slot.clone(), all)
    };
    let model = if model.is_empty() {
        ai_connect::MODEL.to_owned()
    } else {
        model
    };
    let spawned = std::thread::Builder::new()
        .name("ai-chat".into())
        .spawn(move || {
            // The question is kept even when no answer comes.
            keep(port, &slot, turn, &all, true);
            let mut reply = Message::default();
            let mut part = |part: Option<Part>| {
                let mut chat = held(&CHAT);
                if chat.turn != turn {
                    return false;
                }
                if let Some(answer) = chat.held.said.last_mut() {
                    match part {
                        Some(Part::Model(name)) => {
                            reply.model.clone_from(&name);
                            answer.model = name;
                        }
                        Some(Part::Text(text)) => {
                            reply.text.push_str(&text);
                            answer.text.push_str(&text);
                        }
                        None => {}
                    }
                }
                true
            };
            let done = ai_connect::unified_key(port)
                .and_then(|key| ai_chat::ask(port, &key, &model, &said, &mut part));
            let mut chat = held(&CHAT);
            if chat.turn == turn {
                chat.held.running = false;
                if let (Err(error), Some(answer)) = (done, chat.held.said.last_mut()) {
                    answer.error = error;
                }
            }
            drop(chat);
            // As far as it came, when it was stopped or broke off.
            if !reply.text.is_empty() {
                all.push(reply);
                keep(port, &slot, turn, &all, false);
            }
        });
    if spawned.is_err() {
        held(&CHAT).held.running = false;
        return Err(argus_core::tr!("app.invalidRequest"));
    }
    Ok(())
}

/// Takes the last question and its answer out, unless one is being written.
fn take_last(chat: &mut DevAiChat) -> Option<String> {
    let at = chat.said.iter().rposition(|s| s.user)?;
    if chat.running {
        return None;
    }
    let text = chat.said[at].text.clone();
    chat.said.truncate(at);
    Some(text)
}

/// The conversation to save: answers that never came are left out.
fn messages(said: &[DevAiSaid]) -> Vec<Message> {
    said.iter()
        .filter(|s| !s.text.is_empty())
        .map(|s| Message {
            user: s.user,
            text: s.text.clone(),
            model: s.model.clone(),
        })
        .collect()
}

/// What the model is sent: the questions that were answered, their answers
/// and the new question. In a saved chat a question can stand alone.
fn conversation(before: &[DevAiSaid], text: &str) -> Vec<Said> {
    let mut said: Vec<Said> = before
        .windows(2)
        .filter(|pair| pair[0].user && !pair[1].user && !pair[1].text.is_empty())
        .flatten()
        .map(|s| Said {
            user: s.user,
            text: s.text.clone(),
        })
        .collect();
    said.push(Said {
        user: true,
        text: text.to_owned(),
    });
    said
}

#[cfg(test)]
mod tests {
    use super::{conversation, messages, take_last};
    use crate::dev_page::{DevAiChat, DevAiSaid};

    #[test]
    fn asking_again_takes_the_last_question_and_its_answer_out() {
        let said = |user, text: &str| DevAiSaid {
            user,
            text: text.into(),
            ..DevAiSaid::default()
        };
        let mut chat = DevAiChat {
            said: vec![
                said(true, "One"),
                said(false, "1"),
                said(true, "Two"),
                said(false, ""),
            ],
            running: true,
            ..DevAiChat::default()
        };
        assert_eq!(take_last(&mut chat), None);
        chat.running = false;
        assert_eq!(take_last(&mut chat).as_deref(), Some("Two"));
        assert_eq!(chat.said.len(), 2);
        chat.said.clear();
        assert_eq!(take_last(&mut chat), None);
    }

    #[test]
    fn a_question_that_got_no_answer_is_left_out() {
        let said = |user, text: &str| DevAiSaid {
            user,
            text: text.into(),
            ..DevAiSaid::default()
        };
        // The first as a saved chat has it, the last as the page does.
        let before = [
            said(true, "Alone"),
            said(true, "One"),
            said(false, "1"),
            said(true, "Lost"),
            said(false, ""),
        ];
        let kept: Vec<String> = messages(&before).into_iter().map(|m| m.text).collect();
        assert_eq!(kept, ["Alone", "One", "1", "Lost"]);
        let sent = conversation(&before, "Two");
        let texts: Vec<&str> = sent.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(texts, ["One", "1", "Two"]);
        assert!(sent[2].user && !sent[1].user);
    }
}
