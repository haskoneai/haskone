//! The saved chats with hask: the AI router keeps them in its own database
//! on this computer, for its dashboard's chat page, and the app reads and
//! writes the same ones, so that a chat begun in one goes on in the other.
//! What they say never goes into the logs.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::ai::{Answer, request};
use crate::ai_connect::{unreachable, with_session};

/// The longest title made from a question.
const TITLE: usize = 60;
/// The most of an answer read: the router keeps chats up to 20 MB.
const MOST: u64 = 24 * 1024 * 1024;
const WAIT: std::time::Duration = std::time::Duration::from_secs(5);

/// A chat in the list.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SavedChat {
    pub id: u64,
    pub title: String,
    /// When it was last added to, in milliseconds since 1970.
    pub updated: i64,
}

/// A question or an answer in a chat.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Message {
    pub user: bool,
    pub text: String,
    /// The model that answered, when known.
    pub model: String,
    /// The pictures with a question: data URLs, or where the router keeps
    /// them ([`picture`]).
    pub pictures: Vec<Arc<str>>,
}

/// The chats a search found.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FoundChats {
    /// What was searched for, as typed.
    pub words: String,
    /// The latest first.
    pub chats: Vec<FoundChat>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FoundChat {
    pub id: u64,
    /// The message with the words, counted from 0; none when only the title
    /// has them.
    pub at: Option<usize>,
    /// The words with a little of what stands around them.
    pub around: String,
}

/// The chats read for a search, by id, with when each was last added to: the
/// next letter typed reads only what has changed.
pub type Read = std::collections::HashMap<u64, (i64, Vec<Message>)>;

/// Why a chat could not be saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsaved {
    /// It was deleted meanwhile, here or on the dashboard.
    Gone,
    Failed,
}

pub(crate) fn call(
    port: u16,
    token: &str,
    method: &str,
    path: &str,
    body: Option<&str>,
) -> Option<Answer> {
    let path = format!("/api/conversations{path}");
    request(port, method, &path, Some(token), body, WAIT, MOST)
}

/// The saved chats, the latest first.
pub fn list(port: u16) -> Result<Vec<SavedChat>, String> {
    let answer =
        with_session(port, |token| call(port, token, "GET", "", None))?.ok_or_else(unreachable)?;
    Ok(rows(&answer.body))
}

pub(crate) fn rows(body: &str) -> Vec<SavedChat> {
    let read: Vec<Value> = serde_json::from_str(body).unwrap_or_default();
    read.iter()
        .filter_map(|row| {
            Some(SavedChat {
                id: row.get("id")?.as_u64()?,
                title: row.get("title")?.as_str()?.trim().to_owned(),
                updated: row.get("updatedAt").and_then(Value::as_i64).unwrap_or(0),
            })
        })
        .collect()
}

/// What was said in a chat.
pub fn open(port: u16, id: u64) -> Result<Vec<Message>, String> {
    let answer = with_session(port, |token| {
        call(port, token, "GET", &format!("/{id}"), None)
    })?
    .ok_or_else(unreachable)?;
    if answer.status != 200 {
        return Err(format!(
            "the AI router has no such chat (HTTP {})",
            answer.status
        ));
    }
    Ok(said(&stored(&answer.body)))
}

fn stored(body: &str) -> Vec<Value> {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|mut v| v.get_mut("messages").map(Value::take))
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

/// Errors the dashboard keeps in a chat are no answers.
pub(crate) fn is_error(message: &Value) -> bool {
    message.get("isError").and_then(Value::as_bool) == Some(true)
}

pub(crate) fn said(messages: &[Value]) -> Vec<Message> {
    messages
        .iter()
        .filter(|m| !is_error(m))
        .map(|m| Message {
            user: m["role"] == "user",
            text: m["content"].as_str().unwrap_or_default().to_owned(),
            model: m["meta"]["model"].as_str().unwrap_or_default().to_owned(),
            pictures: m["images"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| p.as_str().map(Arc::from))
                .collect(),
        })
        .collect()
}

/// `now` in the router's form, over what it holds: a message that has not
/// changed keeps what only the dashboard shows of it, such as its pictures.
fn merged(held: &[Value], now: &[Message]) -> Vec<Value> {
    let mut old = held.iter().filter(|m| !is_error(m));
    let mut same = true;
    now.iter()
        .map(|m| {
            let role = if m.user { "user" } else { "assistant" };
            let kept = old.next().filter(|o| {
                same && o["role"] == role && o["content"].as_str() == Some(m.text.as_str())
            });
            if let Some(kept) = kept {
                return kept.clone();
            }
            same = false;
            let mut new = json!({ "role": role, "content": m.text });
            if !m.model.is_empty() {
                new["meta"] = json!({ "model": m.model });
            }
            if !m.pictures.is_empty() {
                new["images"] = m.pictures.iter().map(|p| json!(**p)).collect();
            }
            new
        })
        .collect()
}

/// What stands before the checksum of a picture the router keeps.
const KEPT: &str = "attachment:";

/// The pictures of a saved chat as data URLs, in the same order; none in
/// place of one that is gone.
pub fn pictures(port: u16, pictures: &[Arc<str>]) -> Vec<Option<Arc<str>>> {
    if !pictures.iter().any(|p| p.starts_with(KEPT)) {
        return pictures.iter().cloned().map(Some).collect();
    }
    with_session(port, |token| pictures_with(port, token, pictures))
        .unwrap_or_else(|_| vec![None; pictures.len()])
}

/// [`pictures`] within a session there is.
pub(crate) fn pictures_with(
    port: u16,
    token: &str,
    pictures: &[Arc<str>],
) -> Vec<Option<Arc<str>>> {
    let one = |p: &Arc<str>| {
        let Some(sum) = p.strip_prefix(KEPT) else {
            return Some(p.clone());
        };
        if !sum.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let path = format!("/api/conversations/attachments/{sum}");
        let (kind, bytes) = crate::ai::file(port, &path, token, MOST)?;
        kind.starts_with("image/")
            .then(|| data_url(&kind, &bytes).into())
    };
    pictures.iter().map(one).collect()
}

/// A picture as text, as the router takes it.
pub fn data_url(kind: &str, bytes: &[u8]) -> String {
    const SIGNS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = format!("data:{kind};base64,");
    out.reserve(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let n = part.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - part.len()));
        for at in 0..4 {
            out.push(if at <= part.len() {
                SIGNS[(n >> (18 - 6 * at)) as usize & 63] as char
            } else {
                '='
            });
        }
    }
    out
}

/// A chat's title: the first line of its first question, or the name of a
/// file sent without words.
pub(crate) fn title(said: &[Message]) -> String {
    let first = said.iter().find(|m| m.user).map_or("", |m| m.text.as_str());
    let first = match crate::attached::apart(first) {
        ("", files) => files.first().copied().unwrap_or(""),
        (typed, _) => typed,
    };
    let line = first.lines().map(str::trim).find(|l| !l.is_empty());
    let words: Vec<&str> = line.unwrap_or_default().split_whitespace().collect();
    let line = words.join(" ");
    if line.chars().count() <= TITLE {
        return line;
    }
    let cut: String = line.chars().take(TITLE - 1).collect();
    format!("{}…", cut.trim_end())
}

/// The characters in lower case, one for one, so that places stay the same.
fn lower(text: &str) -> Vec<char> {
    text.chars()
        .map(|c| c.to_lowercase().next().unwrap_or(c))
        .collect()
}

fn place(text: &[char], word: &[char]) -> Option<usize> {
    text.windows(word.len()).position(|part| part == word)
}

/// How much stands before the words and in all.
const BEFORE: usize = 24;
const AROUND: usize = 140;

/// What is around the character `at` in `text`, in one line.
fn around(text: &str, at: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut from = at.saturating_sub(BEFORE);
    // From the start of a word, when one is near.
    if from > 0
        && let Some(gap) = chars[from..at].iter().position(|c| c.is_whitespace())
    {
        from += gap + 1;
    }
    let part: String = chars[from..].iter().take(AROUND).collect();
    let line = part.split_whitespace().collect::<Vec<_>>().join(" ");
    if from > 0 { format!("…{line}") } else { line }
}

/// Where a chat has all the words: in one message, else in its title.
fn has(title: &str, said: &[Message], words: &[Vec<char>]) -> Option<(Option<usize>, String)> {
    for (at, message) in said.iter().enumerate() {
        let text = lower(&message.text);
        let places: Option<Vec<usize>> = words.iter().map(|w| place(&text, w)).collect();
        if let Some(first) = places.and_then(|p| p.into_iter().min()) {
            return Some((Some(at), around(&message.text, first)));
        }
    }
    let title = lower(title);
    words
        .iter()
        .all(|w| place(&title, w).is_some())
        .then(|| (None, String::new()))
}

/// Looks for `text` in the titles and the messages of `chats`; capitals make
/// no difference. None when `go_on` said that another search took its place.
pub fn find(
    port: u16,
    chats: &[SavedChat],
    text: &str,
    read: &mut Read,
    go_on: &dyn Fn() -> bool,
) -> Result<Option<FoundChats>, String> {
    let words: Vec<Vec<char>> = text.split_whitespace().map(lower).collect();
    read.retain(|id, _| chats.iter().any(|c| c.id == *id));
    if chats
        .iter()
        .any(|c| read.get(&c.id).is_none_or(|(at, _)| *at != c.updated))
    {
        let whole = with_session(port, |token| {
            for chat in chats {
                if read
                    .get(&chat.id)
                    .is_some_and(|(at, _)| *at == chat.updated)
                {
                    continue;
                }
                if !go_on() {
                    return Some(false);
                }
                let answer = call(port, token, "GET", &format!("/{}", chat.id), None)?;
                // One deleted meanwhile has nothing to find.
                let said = if answer.status == 200 {
                    said(&stored(&answer.body))
                } else {
                    Vec::new()
                };
                read.insert(chat.id, (chat.updated, said));
            }
            Some(true)
        })?
        .ok_or_else(unreachable)?;
        if !whole {
            return Ok(None);
        }
    }
    let found = chats.iter().filter_map(|chat| {
        let (at, around) = has(&chat.title, &read.get(&chat.id)?.1, &words)?;
        Some(FoundChat {
            id: chat.id,
            at,
            around,
        })
    });
    Ok(Some(FoundChats {
        words: text.to_owned(),
        chats: found.collect(),
    }))
}

/// Saves what was said as the chat `id`, or as a new one; its id.
pub fn save(port: u16, id: Option<u64>, said: &[Message]) -> Result<u64, Unsaved> {
    let done = with_session(port, |token| {
        let answer = match id {
            None => {
                let body = json!({
                    "title": title(said),
                    "messages": merged(&[], said),
                    "model": crate::ai_connect::MODEL,
                });
                call(port, token, "POST", "", Some(&body.to_string()))?
            }
            Some(id) => {
                let path = format!("/{id}");
                let held = call(port, token, "GET", &path, None)?;
                if held.status != 200 {
                    return Some(held);
                }
                let body = json!({ "messages": merged(&stored(&held.body), said) });
                call(port, token, "PUT", &path, Some(&body.to_string()))?
            }
        };
        Some(answer)
    });
    let answer = done.ok().flatten().ok_or(Unsaved::Failed)?;
    match answer.status {
        200 | 201 => serde_json::from_str::<Value>(&answer.body)
            .ok()
            .and_then(|v| v.get("id")?.as_u64())
            .ok_or(Unsaved::Failed),
        404 => Err(Unsaved::Gone),
        _ => Err(Unsaved::Failed),
    }
}

/// Saves `said`, the beginning of the chat `id`, as a chat of its own, which
/// keeps what the dashboard added to it; the id of the new one.
pub fn branch(port: u16, id: Option<u64>, said: &[Message]) -> Result<u64, String> {
    let answer = with_session(port, |token| {
        let list = rows(&call(port, token, "GET", "", None)?.body);
        let from: Value = match id {
            Some(id) => {
                let held = call(port, token, "GET", &format!("/{id}"), None)?;
                // Deleted meanwhile: what the page shows is enough.
                serde_json::from_str(&held.body).unwrap_or_default()
            }
            None => Value::Null,
        };
        let name = from["title"].as_str().map(str::trim).unwrap_or_default();
        let name = if name.is_empty() {
            title(said)
        } else {
            name.to_owned()
        };
        let held: Vec<Value> = from["messages"].as_array().cloned().unwrap_or_default();
        let mut body = json!({
            "title": numbered(&name, &list),
            "messages": merged(&held, said),
            "model": from["model"].as_str().unwrap_or(crate::ai_connect::MODEL),
        });
        if from["systemPrompt"].is_string() {
            body["systemPrompt"] = from["systemPrompt"].clone();
        }
        call(port, token, "POST", "", Some(&body.to_string()))
    })?
    .ok_or_else(unreachable)?;
    serde_json::from_str::<Value>(&answer.body)
        .ok()
        .filter(|_| matches!(answer.status, 200 | 201))
        .and_then(|v| v.get("id")?.as_u64())
        .ok_or_else(|| {
            format!(
                "the AI router did not save the copy (HTTP {})",
                answer.status
            )
        })
}

/// The title of a copy: with the next number that is free.
fn numbered(title: &str, chats: &[SavedChat]) -> String {
    let number = |title: &str| {
        let (_, n) = title.strip_suffix(')')?.rsplit_once(" (")?;
        n.parse::<u32>().ok().filter(|n| (2..1000).contains(n))
    };
    let base = match number(title) {
        Some(_) => title.rsplit_once(" (").map_or(title, |(base, _)| base),
        None => title,
    };
    // The router takes 200 units of UTF-16; no character has more than two.
    let base: String = base.chars().take(95).collect();
    let base = base.trim_end();
    (2..)
        .map(|n| format!("{base} ({n})"))
        .find(|name| chats.iter().all(|c| c.title != *name))
        .unwrap_or_default()
}

/// Deletes a chat; one already gone is as good.
pub fn remove(port: u16, id: u64) -> Result<(), String> {
    let answer = with_session(port, |token| {
        call(port, token, "DELETE", &format!("/{id}"), None)
    })?
    .ok_or_else(unreachable)?;
    match answer.status {
        200 | 404 => Ok(()),
        status => Err(format!(
            "the AI router did not delete the chat (HTTP {status})"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Message, SavedChat, data_url, has, lower, merged, numbered, rows, said, stored, title,
    };
    use serde_json::json;

    fn message(user: bool, text: &str, model: &str) -> Message {
        Message {
            user,
            text: text.into(),
            model: model.into(),
            pictures: Vec::new(),
        }
    }

    #[test]
    fn a_picture_becomes_text() {
        assert_eq!(
            data_url("image/png", b"Tea!"),
            "data:image/png;base64,VGVhIQ=="
        );
        assert_eq!(data_url("image/png", b"Cup"), "data:image/png;base64,Q3Vw");
    }

    #[test]
    fn a_new_question_keeps_its_pictures() {
        let mut asked = message(true, "", "");
        asked.pictures = vec!["data:image/png;base64,AA==".into()];
        let out = merged(&[], &[asked]);
        assert_eq!(out[0]["images"], json!(["data:image/png;base64,AA=="]));
        // The router keeps the picture; the text alone tells the rest.
        let held = [json!({ "role": "user", "content": "", "images": ["attachment:ab"] })];
        assert_eq!(&*said(&held)[0].pictures[0], "attachment:ab");
    }

    #[test]
    fn a_title_is_the_first_line_of_the_first_question() {
        assert_eq!(
            title(&[message(true, "\n  Fix   this\nquery", "")]),
            "Fix this"
        );
        let long = title(&[message(true, &"word ".repeat(40), "")]);
        assert!(long.chars().count() <= super::TITLE && long.ends_with('…'));
        assert_eq!(title(&[]), "");
        let file = crate::attached::with_files("", [("notes.txt", "Tea")]);
        assert_eq!(title(&[message(true, &file, "")]), "notes.txt");
    }

    #[test]
    fn messages_that_stay_keep_what_the_dashboard_added() {
        let held = [
            json!({ "role": "user", "content": "What is this?", "images": ["attachment:ab"] }),
            json!({ "role": "assistant", "content": "", "isError": true }),
            json!({ "role": "assistant", "content": "A cat", "meta": { "model": "a", "latency": 5 } }),
        ];
        let mut now = said(&held);
        assert_eq!(now.len(), 2);
        now.push(message(true, "Sure?", ""));
        now.push(message(false, "Yes", "b"));
        let out = merged(&held, &now);
        assert_eq!((&out[0], &out[1]), (&held[0], &held[2]));
        assert_eq!(out[2], json!({ "role": "user", "content": "Sure?" }));
        assert_eq!(out[3]["meta"]["model"], "b");
        // Asked again: another answer takes the place of the old one.
        let again = merged(&held, &[now[0].clone(), message(false, "A dog", "b")]);
        assert_eq!(again[0], held[0]);
        assert_eq!(again[1]["content"], "A dog");
        assert!(again[1]["meta"].get("latency").is_none());
    }

    #[test]
    fn a_search_finds_all_words_in_one_message_or_the_title() {
        let words = |text: &str| text.split_whitespace().map(lower).collect::<Vec<_>>();
        let said = [
            message(true, "Why is the Orders query slow?", ""),
            message(false, "An index on the\n\ncustomer column helps it.", "a"),
        ];
        let find = |text: &str| has("Speed up a report", &said, &words(text));
        assert_eq!(
            find("QUERY orders"),
            Some((Some(0), "Why is the Orders query slow?".into()))
        );
        assert_eq!(
            find("customer"),
            Some((Some(1), "An index on the customer column helps it.".into()))
        );
        assert_eq!(find("report"), Some((None, String::new())));
        // The words of two messages are no match.
        assert_eq!(find("orders customer"), None);
    }

    #[test]
    fn what_is_found_shows_with_a_little_around_it() {
        let said = [message(
            true,
            &format!("{}ÄRGER {}", "wort ".repeat(40), "und ".repeat(90)),
            "",
        )];
        let (_, around) = has("", &said, &[lower("ärger")]).unwrap();
        assert!(around.starts_with("…wort ") && around.contains("ÄRGER und"));
        assert!(around.chars().count() <= super::AROUND + 1);
    }

    #[test]
    fn a_copy_gets_the_next_free_number() {
        let chat = |title: &str| SavedChat {
            title: title.into(),
            ..SavedChat::default()
        };
        assert_eq!(numbered("Tea", &[chat("Tea")]), "Tea (2)");
        let chats = [chat("Tea"), chat("Tea (2)")];
        assert_eq!(numbered("Tea", &chats), "Tea (3)");
        assert_eq!(numbered("Tea (2)", &chats), "Tea (3)");
        // A year is part of the name.
        assert_eq!(numbered("Plan (2027)", &[]), "Plan (2027) (2)");
        let long = numbered(&"😀".repeat(100), &[]);
        assert!(long.encode_utf16().count() <= 200 && long.ends_with(" (2)"));
    }

    /// Against the AI router that runs on this computer; it deletes the two
    /// chats it makes.
    #[test]
    #[ignore = "needs a running AI router"]
    fn a_copy_leaves_the_first_chat_as_it_was() {
        let port = 31415;
        let whole = [
            message(true, "Branch test", ""),
            message(false, "Yes", "a"),
            message(true, "More", ""),
            message(false, "No", "b"),
        ];
        let id = super::save(port, None, &whole).unwrap();
        let copy = super::branch(port, Some(id), &whole[..2]);
        let first = super::open(port, id);
        let second = copy.as_ref().map(|id| super::open(port, *id));
        let listed = super::list(port).unwrap();
        super::remove(port, id).unwrap();
        let copy = *copy.as_ref().unwrap();
        super::remove(port, copy).unwrap();
        assert_eq!(first.unwrap(), whole);
        assert_eq!(second.unwrap().unwrap(), whole[..2]);
        let row = listed.iter().find(|c| c.id == copy).unwrap();
        assert!(row.title.starts_with("Branch test ("), "{}", row.title);
    }

    /// Against the AI router that runs on this computer; it deletes the one
    /// chat it makes.
    #[test]
    #[ignore = "needs a running AI router"]
    fn a_chat_is_saved_continued_and_deleted() {
        let port = 31415;
        let first = [message(true, "Test chat", ""), message(false, "Yes", "a")];
        let id = super::save(port, None, &first).unwrap();
        let mut said = first.to_vec();
        said.push(message(true, "More", ""));
        let again = super::save(port, Some(id), &said);
        let read = super::open(port, id);
        let listed = super::list(port).unwrap();
        let mut kept = super::Read::new();
        let hit = super::find(port, &listed, "test CHAT", &mut kept, &|| true).unwrap();
        let stopped = super::find(port, &listed, "x", &mut super::Read::new(), &|| false);
        assert_eq!(stopped, Ok(None));
        let hit = hit.unwrap().chats.into_iter().find(|c| c.id == id);
        assert_eq!(hit.unwrap().at, Some(0));
        super::remove(port, id).unwrap();
        assert_eq!(again, Ok(id));
        assert_eq!(read.unwrap(), said);
        let row = listed.iter().find(|c| c.id == id).unwrap();
        assert!(row.title == "Test chat" && row.updated > 0);
        assert_eq!(
            super::save(port, Some(id), &said),
            Err(super::Unsaved::Gone)
        );
        assert!(super::list(port).unwrap().iter().all(|c| c.id != id));
    }

    #[test]
    fn a_list_or_chat_that_cannot_be_read_is_empty() {
        assert!(rows("<html>").is_empty() && stored("{}").is_empty());
        let list = rows(r#"[{"id":3,"title":" Tea ","updatedAt":12},{"title":"no id"}]"#);
        assert_eq!(
            (list.len(), list[0].id, list[0].title.as_str()),
            (1, 3, "Tea")
        );
    }
}
