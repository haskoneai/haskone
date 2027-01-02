//! The saved chats with hask as files: one or all of them as JSON, which
//! can be brought back, or as Markdown, for reading; and chats brought in
//! from such a JSON file or from ChatGPT's export. Used by the app and by
//! the gateway for the dashboard. What the chats say never goes into the
//! logs.

use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Read, Seek, SeekFrom};
use std::sync::Arc;

use serde::de::{Deserializer, SeqAccess, Visitor};
use serde_json::{Value, json};

use crate::ai_chats::{SavedChat, call, is_error, pictures_with, rows, said, title};
use crate::ai_connect::{unreachable, with_session};

/// What marks haskone's own file.
const FORMAT: &str = "hask-chats";
const VERSION: u64 = 1;
/// The most text read from a file, once it is unpacked.
const MOST: u64 = 400 * 1024 * 1024;
/// The router's limits, in the units it counts: UTF-16 and bytes.
const TITLE: usize = 200;
const MODEL: usize = 200;
const PROMPT: usize = 32_000;
const PICTURE: usize = 1_200_000 / 3 * 4 + 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Form {
    Json,
    Markdown,
}

impl Form {
    pub fn ending(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Markdown => "md",
        }
    }
}

/// The words a Markdown file needs, in the reader's language.
pub struct Words {
    /// Over what the user wrote.
    pub you: String,
    /// In place of each picture.
    pub picture: String,
}

/// What became of the chats in a file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Brought {
    pub new: usize,
    /// Left out: the same chat is saved already.
    pub known: usize,
    /// Not taken by the router, such as one over its 20 MB.
    pub refused: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotBrought {
    /// No file of chats, or none in it.
    NoChats,
    Large,
    /// The router stopped answering; what was brought until then stays.
    Stopped(Brought),
    Router(String),
}

/// A chat on its way in or out, its messages in the router's form.
#[derive(Clone, Debug, Default, PartialEq)]
struct Chat {
    title: String,
    /// In milliseconds since 1970; 0: unknown.
    updated: i64,
    model: Option<String>,
    prompt: Option<String>,
    messages: Vec<Value>,
}

/// A name for the file: after the chat, or for all of them after the `day`.
pub fn file_name(chat: Option<&str>, day: &str, form: Form) -> String {
    let clean: String = chat
        .unwrap_or_default()
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .take(80)
        .collect();
    let words: Vec<&str> = clean.split_whitespace().collect();
    let name = words.join(" ");
    let name = name.trim_matches(['.', ' ']);
    let ending = form.ending();
    if name.is_empty() {
        format!("hask chats {day}.{ending}")
    } else {
        format!("hask - {name}.{ending}")
    }
}

/// The chat `id`, or all of them, as the text of a file; with how many.
pub fn export(
    port: u16,
    id: Option<u64>,
    form: Form,
    words: &Words,
) -> Result<(String, usize), String> {
    let chats = with_session(port, |token| {
        let list = rows(&call(port, token, "GET", "", None)?.body);
        let mut chats = Vec::new();
        for row in list.iter().filter(|c| id.is_none_or(|id| id == c.id)) {
            // One deleted meanwhile is left out.
            if let Some(chat) = read_saved(port, token, row)? {
                chats.push(chat);
            }
        }
        if form == Form::Json {
            for chat in &mut chats {
                carry_pictures(port, token, chat);
            }
        }
        Some(chats)
    })?
    .ok_or_else(unreachable)?;
    if chats.is_empty() {
        return Err("there is no such chat".into());
    }
    let text = match form {
        Form::Json => as_json(&chats),
        Form::Markdown => as_markdown(&chats, words),
    };
    Ok((text, chats.len()))
}

/// A saved chat; the inner none: it is gone. Errors the dashboard keeps in
/// it are left out.
fn read_saved(port: u16, token: &str, row: &SavedChat) -> Option<Option<Chat>> {
    let answer = call(port, token, "GET", &format!("/{}", row.id), None)?;
    if answer.status != 200 {
        return Some(None);
    }
    let read: Value = serde_json::from_str(&answer.body).ok()?;
    let mut chat = from_hask(&read);
    chat.updated = row.updated;
    Some(Some(chat))
}

/// Puts the pictures themselves where the router keeps references to them.
fn carry_pictures(port: u16, token: &str, chat: &mut Chat) {
    for message in &mut chat.messages {
        let Some(held) = message["images"].as_array() else {
            continue;
        };
        let held: Vec<Arc<str>> = held
            .iter()
            .filter_map(|p| p.as_str().map(Arc::from))
            .collect();
        message["images"] = pictures_with(port, token, &held)
            .into_iter()
            .flatten()
            .map(|p| json!(*p))
            .collect();
    }
}

fn as_json(chats: &[Chat]) -> String {
    let chats: Vec<Value> = chats
        .iter()
        .map(|chat| {
            let mut out = json!({
                "title": chat.title,
                "updated": chat.updated,
                "messages": chat.messages,
            });
            if let Some(model) = &chat.model {
                out["model"] = json!(model);
            }
            if let Some(prompt) = &chat.prompt {
                out["systemPrompt"] = json!(prompt);
            }
            out
        })
        .collect();
    let all = json!({ "format": FORMAT, "version": VERSION, "chats": chats });
    serde_json::to_string_pretty(&all).unwrap_or_default()
}

fn as_markdown(chats: &[Chat], words: &Words) -> String {
    let chats: Vec<String> = chats
        .iter()
        .map(|chat| {
            let title = chat.title.split_whitespace().collect::<Vec<_>>().join(" ");
            let mut out = format!("# {}\n", if title.is_empty() { "hask" } else { &title });
            if chat.updated > 0 {
                let at = crate::clock::format_utc((chat.updated / 1000).unsigned_abs());
                out.push_str(&format!("\n*{} UTC*\n", &at[..16]));
            }
            for message in said(&chat.messages) {
                let who = if message.user {
                    words.you.clone()
                } else if message.model.is_empty() {
                    "hask".to_owned()
                } else {
                    let model = crate::model_names::friendly(&message.model).title;
                    format!("hask ({model})")
                };
                out.push_str(&format!("\n## {who}\n"));
                if !message.text.trim().is_empty() {
                    out.push_str(&format!("\n{}\n", message.text.trim()));
                }
                for _ in &message.pictures {
                    out.push_str(&format!("\n*{}*\n", words.picture));
                }
            }
            out
        })
        .collect();
    chats.join("\n---\n\n")
}

/// Brings in the chats of a file: haskone's own JSON, or ChatGPT's export
/// as the ZIP file it comes in or the `conversations.json` inside.
pub fn import(port: u16, file: impl Read + Seek) -> Result<Brought, NotBrought> {
    let chats = read(file)?;
    let mut done = Brought::default();
    let whole = with_session(port, |token| bring(port, token, chats, &mut done))
        .map_err(NotBrought::Router)?;
    whole.map(|()| done).ok_or(NotBrought::Stopped(done))
}

/// Saves the chats, the oldest first, so that the list has the latest on top.
fn bring(port: u16, token: &str, chats: Vec<Chat>, done: &mut Brought) -> Option<()> {
    let saved = rows(&call(port, token, "GET", "", None)?.body);
    // The chats with each title that are saved, read once it comes up.
    let mut looked: HashSet<String> = HashSet::new();
    let mut known: HashSet<u64> = HashSet::new();
    for chat in chats {
        if looked.insert(chat.title.clone()) {
            for row in saved.iter().filter(|row| row.title == chat.title) {
                if let Some(held) = read_saved(port, token, row)? {
                    known.insert(mark(&held));
                }
            }
        }
        if !known.insert(mark(&chat)) {
            done.known += 1;
            continue;
        }
        let answer = call(port, token, "POST", "", Some(&body(&chat, false)))?;
        let answer = if answer.status == 400 {
            // Something about a message the router does not know.
            call(port, token, "POST", "", Some(&body(&chat, true)))?
        } else {
            answer
        };
        match answer.status {
            200 | 201 => done.new += 1,
            _ => done.refused += 1,
        }
    }
    Some(())
}

/// The same for two chats that say the same under the same title.
fn mark(chat: &Chat) -> u64 {
    let mut hash = DefaultHasher::new();
    chat.title.trim().hash(&mut hash);
    for message in &chat.messages {
        message["role"].as_str().hash(&mut hash);
        message["content"].as_str().hash(&mut hash);
    }
    hash.finish()
}

/// A chat as the router takes it; `plain`: of the answers only who gave them.
fn body(chat: &Chat, plain: bool) -> String {
    let mut messages = chat.messages.clone();
    if plain {
        for message in &mut messages {
            let Some(meta) = message.get("meta").cloned() else {
                continue;
            };
            let mut kept = json!({});
            for key in ["platform", "model"] {
                if meta[key].is_string() {
                    kept[key] = meta[key].clone();
                }
            }
            message["meta"] = kept;
        }
    }
    let model = chat.model.as_deref().unwrap_or(crate::ai_connect::MODEL);
    let mut body = json!({ "title": chat.title, "messages": messages, "model": model });
    if let Some(prompt) = &chat.prompt {
        body["systemPrompt"] = json!(prompt);
    }
    body.to_string()
}

/// The first four bytes; the file is at its start again.
fn starts_with(file: &mut (impl Read + Seek)) -> std::io::Result<Vec<u8>> {
    let mut start = Vec::new();
    file.seek(SeekFrom::Start(0))?;
    file.by_ref().take(4).read_to_end(&mut start)?;
    file.seek(SeekFrom::Start(0))?;
    Ok(start)
}

/// The chats in a file, the oldest first.
fn read(mut file: impl Read + Seek) -> Result<Vec<Chat>, NotBrought> {
    let start = starts_with(&mut file).map_err(|_| NotBrought::NoChats)?;
    let mut chats = if start == b"PK\x03\x04" {
        unpack(file)?
    } else {
        parse(&limited(file, MOST)?)
    };
    for chat in &mut chats {
        tidy(chat);
    }
    chats.retain(|chat| !chat.messages.is_empty());
    if chats.is_empty() {
        return Err(NotBrought::NoChats);
    }
    // Files have the latest first; those without a date stay in that order.
    chats.reverse();
    chats.sort_by_key(|chat| chat.updated);
    Ok(chats)
}

fn limited(from: impl Read, most: u64) -> Result<Vec<u8>, NotBrought> {
    let mut text = Vec::new();
    from.take(most + 1)
        .read_to_end(&mut text)
        .map_err(|_| NotBrought::NoChats)?;
    if text.len() as u64 > most {
        return Err(NotBrought::Large);
    }
    Ok(text)
}

/// Whether a file in a ZIP holds chats: `conversations.json`, or in large
/// exports `conversations-000.json` and so on.
fn holds_chats(name: &str) -> bool {
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    name.strip_prefix("conversations")
        .and_then(|rest| rest.strip_suffix(".json"))
        .is_some_and(|n| {
            n.chars()
                .all(|c| c.is_ascii_digit() || c == '-' || c == '_')
        })
}

fn unpack(file: impl Read + Seek) -> Result<Vec<Chat>, NotBrought> {
    let mut zip = zip::ZipArchive::new(file).map_err(|_| NotBrought::NoChats)?;
    let mut names: Vec<String> = zip
        .file_names()
        .flatten()
        .filter(|name| holds_chats(name))
        .map(|name| name.into_owned())
        .collect();
    names.sort();
    let mut left = MOST;
    let mut chats = Vec::new();
    for name in names {
        let entry = zip.by_name(&name).map_err(|_| NotBrought::NoChats)?;
        let text = limited(entry, left)?;
        left -= text.len() as u64;
        chats.extend(parse(&text));
    }
    Ok(chats)
}

fn parse(text: &[u8]) -> Vec<Chat> {
    let text = text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(text);
    if text.trim_ascii_start().starts_with(b"[") {
        return serde_json::from_slice::<Export>(text).map_or_else(|_| Vec::new(), |e| e.0);
    }
    let Ok(read) = serde_json::from_slice::<Value>(text) else {
        return Vec::new();
    };
    // A later version adds fields; what this one knows stays.
    if read["format"] != FORMAT {
        return Vec::new();
    }
    let chats = read["chats"].as_array();
    chats.into_iter().flatten().map(from_hask).collect()
}

/// A chat of haskone's own file, or as the router tells it.
fn from_hask(read: &Value) -> Chat {
    let text = |key: &str| read[key].as_str().map(str::to_owned);
    let messages = read["messages"].as_array();
    Chat {
        title: text("title").unwrap_or_default().trim().to_owned(),
        updated: read["updated"].as_i64().unwrap_or(0),
        model: text("model"),
        prompt: text("systemPrompt"),
        messages: messages
            .into_iter()
            .flatten()
            .filter(|m| !is_error(m))
            .filter_map(message)
            .collect(),
    }
}

/// A message with only what the router keeps; none when it is no message.
fn message(read: &Value) -> Option<Value> {
    let role = read["role"]
        .as_str()
        .filter(|r| matches!(*r, "user" | "assistant"))?;
    let mut out = json!({ "role": role, "content": read["content"].as_str()? });
    let images: Vec<&Value> = read["images"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| p.is_string())
        .collect();
    if !images.is_empty() {
        out["images"] = json!(images);
    }
    if read["reasoning"].is_string() {
        out["reasoning"] = read["reasoning"].clone();
    }
    if read["meta"].is_object() {
        out["meta"] = read["meta"].clone();
    }
    Some(out)
}

/// Brings a chat from a file within the router's limits.
fn tidy(chat: &mut Chat) {
    for message in &mut chat.messages {
        if let Some(images) = message.get_mut("images").and_then(Value::as_array_mut) {
            // A reference means nothing outside the router it came from.
            images.retain(|p| p.as_str().is_some_and(is_picture));
        }
        // A question may be no more than its picture; an answer without
        // words is none.
        let bare = message["content"]
            .as_str()
            .is_none_or(|t| t.trim().is_empty());
        if bare && message["images"].as_array().is_none_or(Vec::is_empty) {
            *message = Value::Null;
        }
    }
    chat.messages.retain(|m| !m.is_null());
    if chat.title.trim().is_empty() {
        chat.title = title(&said(&chat.messages));
    }
    let mut units = 0;
    chat.title = chat
        .title
        .trim()
        .chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= TITLE
        })
        .collect::<String>()
        .trim_end()
        .to_owned();
    chat.model = chat.model.take().filter(|m| m.len() <= MODEL);
    chat.prompt = chat.prompt.take().filter(|p| p.len() <= PROMPT);
}

fn is_picture(url: &str) -> bool {
    url.len() <= PICTURE
        && ["png", "jpeg", "webp", "gif"]
            .iter()
            .any(|kind| url.starts_with(&format!("data:image/{kind};base64,")))
}

/// ChatGPT's list of chats, read one at a time: together they can be
/// hundreds of megabytes, mostly of what is not needed here.
struct Export(Vec<Chat>);

impl<'de> serde::Deserialize<'de> for Export {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct List;
        impl<'de> Visitor<'de> for List {
            type Value = Export;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a list of chats")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<Export, A::Error> {
                let mut chats = Vec::new();
                while let Some(read) = list.next_element::<Value>()? {
                    chats.extend(from_chatgpt(&read));
                }
                Ok(Export(chats))
            }
        }
        from.deserialize_seq(List)
    }
}

/// ChatGPT keeps every version of a chat in a tree (`mapping`): the one it
/// showed last runs from `current_node` up to the root.
fn from_chatgpt(read: &Value) -> Option<Chat> {
    let nodes = read["mapping"].as_object()?;
    let mut at = read["current_node"].as_str().or_else(|| latest(nodes));
    let mut path = Vec::new();
    while let Some(node) = at.and_then(|id| nodes.get(id)) {
        path.push(&node["message"]);
        if path.len() > nodes.len() {
            break;
        }
        at = node["parent"].as_str();
    }
    let mut messages: Vec<Value> = Vec::new();
    for read in path.into_iter().rev() {
        let Some((user, text, model)) = chatgpt_message(read) else {
            continue;
        };
        // An answer in parts, with searches or programs run between them.
        if !user
            && let Some(last) = messages.last_mut()
            && last["role"] == "assistant"
        {
            let before = last["content"].as_str().unwrap_or_default();
            last["content"] = json!(format!("{before}\n\n{text}"));
            continue;
        }
        let role = if user { "user" } else { "assistant" };
        let mut message = json!({ "role": role, "content": text });
        if let Some(model) = model {
            message["meta"] = json!({ "model": model });
        }
        messages.push(message);
    }
    let seconds = read["update_time"]
        .as_f64()
        .or_else(|| read["create_time"].as_f64());
    Some(Chat {
        title: read["title"].as_str().unwrap_or_default().to_owned(),
        updated: seconds.map_or(0, |s| (s * 1000.) as i64),
        messages,
        ..Chat::default()
    })
}

fn latest(nodes: &serde_json::Map<String, Value>) -> Option<&str> {
    let time = |node: &Value| node["message"]["create_time"].as_f64().unwrap_or(0.);
    nodes
        .iter()
        .max_by(|a, b| time(a.1).total_cmp(&time(b.1)))
        .map(|(id, _)| id.as_str())
}

/// What a message said, by whom and with which model; none for what ChatGPT
/// did not show as a message: instructions, tools and their results.
fn chatgpt_message(read: &Value) -> Option<(bool, String, Option<&str>)> {
    let user = match read["author"]["role"].as_str()? {
        "user" => true,
        "assistant" => false,
        _ => return None,
    };
    let to = read["recipient"].as_str().unwrap_or("all");
    let hidden = read["metadata"]["is_visually_hidden_from_conversation"] == true;
    let kind = read["content"]["content_type"].as_str().unwrap_or("text");
    if hidden || to != "all" || !matches!(kind, "text" | "multimodal_text") {
        return None;
    }
    let parts: Vec<&str> = read["content"]["parts"]
        .as_array()?
        .iter()
        .filter_map(|part| {
            // Pictures are separate files in the export; speech has its text.
            let text = part.as_str().or_else(|| part["text"].as_str());
            let picture = part["content_type"] == "image_asset_pointer";
            text.or(picture.then_some("[image]"))
        })
        .collect();
    let text = without_marks(&parts.join("\n")).trim().to_owned();
    let model = (!user)
        .then(|| read["metadata"]["model_slug"].as_str())
        .flatten();
    (!text.is_empty()).then_some((user, text, model))
}

/// Without the references to sources, which only ChatGPT's page can show.
fn without_marks(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(from) = rest.find('\u{e200}') {
        let Some(len) = rest[from..].find('\u{e201}') else {
            break;
        };
        out.push_str(&rest[..from]);
        rest = &rest[from + len + '\u{e201}'.len_utf8()..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::{
        Brought, Chat, Form, NotBrought, Words, as_json, as_markdown, body, file_name, mark, read,
    };
    use serde_json::{Value, json};
    use std::io::{Cursor, Write};

    fn words() -> Words {
        Words {
            you: "You".into(),
            picture: "Picture".into(),
        }
    }

    fn sample() -> Chat {
        Chat {
            title: "Slow query".into(),
            updated: 1_797_768_245_000,
            model: Some("auto".into()),
            prompt: Some("Be brief".into()),
            messages: vec![
                json!({ "role": "user", "content": "Why?", "images": ["data:image/png;base64,AA=="] }),
                json!({ "role": "assistant", "content": "No index.", "reasoning": "Hm",
                    "meta": { "model": "llama-3.3-70b", "latency": 5 } }),
            ],
        }
    }

    fn from(text: &str) -> Result<Vec<Chat>, NotBrought> {
        read(Cursor::new(text.as_bytes().to_vec()))
    }

    fn node(parent: Option<&str>, role: &str, parts: Value, more: Value) -> Value {
        let mut message = json!({ "author": { "role": role }, "recipient": "all",
            "content": { "content_type": "text", "parts": parts }, "metadata": {} });
        for (key, value) in more.as_object().unwrap() {
            message[key] = value.clone();
        }
        json!({ "parent": parent, "message": message })
    }

    fn chatgpt() -> Value {
        json!([{
            "title": "Tea", "create_time": 1.0, "update_time": 1_700_000_000.5,
            "current_node": "g",
            "mapping": {
                "root": { "parent": null, "message": null },
                "a": node(Some("root"), "system", json!([""]), json!({})),
                "b": node(Some("a"), "user", json!(["How long?"]), json!({})),
                "old": node(Some("b"), "assistant", json!(["An hour"]), json!({})),
                "c": node(Some("b"), "assistant", json!(["I look."]),
                    json!({ "metadata": { "model_slug": "gpt-5" } })),
                "d": node(Some("c"), "assistant", json!(["query"]), json!({ "recipient": "web" })),
                "e": node(Some("d"), "tool", json!(["page"]), json!({})),
                "f": node(Some("e"), "assistant",
                    json!(["Three minutes\u{e200}cite\u{e202}turn0\u{e201}."]), json!({})),
                "g": node(Some("f"), "user",
                    json!([{ "content_type": "image_asset_pointer" }, "Like this?"]),
                    json!({ "content": { "content_type": "multimodal_text",
                        "parts": [{ "content_type": "image_asset_pointer" }, "Like this?"] } })),
            }
        }])
    }

    #[test]
    fn what_is_exported_as_json_comes_back_the_same() {
        let text = as_json(&[sample()]);
        let back = from(&text).unwrap();
        assert_eq!(back, [sample()]);
        assert_eq!(mark(&back[0]), mark(&sample()));
        // Saved with a byte order mark by an editor.
        assert_eq!(from(&format!("\u{feff}{text}")).unwrap().len(), 1);
    }

    #[test]
    fn markdown_names_who_said_what() {
        let text = as_markdown(&[sample(), sample()], &words());
        assert!(
            text.starts_with(
                "# Slow query\n\n*2026-12-20 12:04 UTC*\n\n## You\n\nWhy?\n\n*Picture*\n\n## hask ("
            ),
            "{text}"
        );
        assert_eq!(text.matches("\n---\n\n# Slow query").count(), 1);
    }

    #[test]
    fn chatgpts_export_brings_what_it_showed_last() {
        let chats = from(&chatgpt().to_string()).unwrap();
        let chat = &chats[0];
        assert_eq!(
            (chat.title.as_str(), chat.updated),
            ("Tea", 1_700_000_000_500)
        );
        assert_eq!(
            chat.messages,
            [
                json!({ "role": "user", "content": "How long?" }),
                json!({ "role": "assistant", "content": "I look.\n\nThree minutes.",
                    "meta": { "model": "gpt-5" } }),
                json!({ "role": "user", "content": "[image]\nLike this?" }),
            ]
        );
    }

    #[test]
    fn a_tree_that_loops_or_breaks_off_ends() {
        let mut list = chatgpt();
        list[0]["mapping"]["b"]["parent"] = json!("g");
        assert!(from(&list.to_string()).is_ok());
        list[0]["mapping"]["f"]["parent"] = json!("gone");
        list[0]["current_node"] = Value::Null;
        list[0]["mapping"]["f"]["message"]["create_time"] = json!(5.0);
        let chats = from(&list.to_string()).unwrap();
        assert_eq!(chats[0].messages.len(), 1);
    }

    #[test]
    fn a_zip_brings_all_its_lists_of_chats() {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let how = zip::write::SimpleFileOptions::default();
        let mut later = chatgpt();
        later[0]["title"] = json!("Later");
        later[0]["update_time"] = json!(1_800_000_000);
        for (name, text) in [
            ("x/conversations-000.json", later.to_string()),
            ("x/conversations-001.json", chatgpt().to_string()),
            ("x/shared_conversations.json", "[1]".into()),
            ("chat.html", "<html>".into()),
        ] {
            zip.start_file(name, how).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        let chats = read(zip.finish().unwrap()).unwrap();
        let titles: Vec<&str> = chats.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles, ["Tea", "Later"]);
    }

    #[test]
    fn a_file_without_chats_says_so() {
        for text in [
            "",
            "Hello",
            "{}",
            "[]",
            "[1, {\"chat_messages\": []}]",
            r#"{"format":"hask-chats","chats":[]}"#,
            r#"{"format":"hask-chats","chats":[{"messages":[{"role":"system","content":"x"}]}]}"#,
            "PK\u{3}\u{4}broken",
        ] {
            assert_eq!(from(text), Err(NotBrought::NoChats), "{text}");
        }
    }

    #[test]
    fn a_chat_is_brought_within_the_routers_limits() {
        let long = "😀".repeat(150);
        let text = json!({ "format": "hask-chats", "version": 9, "chats": [
            { "title": long, "model": "m".repeat(300), "messages": [
                { "role": "user", "content": "", "images": ["attachment:ab", "file:///x", 5] },
                { "role": "user", "content": "Hi", "images": ["data:image/svg+xml;base64,AA=="] },
                { "role": "assistant", "content": "", "isError": true },
            ] },
            { "title": " ", "messages": [{ "role": "user", "content": "First line\nmore" }] },
        ] });
        let chats = from(&text.to_string()).unwrap();
        assert_eq!(chats[0].title, "First line");
        assert_eq!(chats[1].title.encode_utf16().count(), 200);
        assert_eq!((chats[1].messages.len(), chats[1].model.clone()), (1, None));
    }

    #[test]
    fn the_plain_form_keeps_only_who_answered() {
        let whole: Value = serde_json::from_str(&body(&sample(), false)).unwrap();
        assert_eq!(whole["messages"][1]["meta"]["latency"], 5);
        let plain: Value = serde_json::from_str(&body(&sample(), true)).unwrap();
        assert_eq!(
            plain["messages"][1]["meta"],
            json!({ "model": "llama-3.3-70b" })
        );
        assert_eq!(plain["systemPrompt"], "Be brief");
    }

    #[test]
    fn a_file_gets_a_name_windows_takes() {
        assert_eq!(
            file_name(Some("Why: a/b?\n "), "", Form::Markdown),
            "hask - Why a b.md"
        );
        assert_eq!(
            file_name(None, "2027-01-02", Form::Json),
            "hask chats 2027-01-02.json"
        );
        assert_eq!(
            file_name(Some("..."), "2027-01-02", Form::Json),
            "hask chats 2027-01-02.json"
        );
    }

    /// Against the AI router that runs on this computer; it deletes the one
    /// chat it makes.
    #[test]
    #[ignore = "needs a running AI router"]
    fn a_chat_goes_out_and_comes_back() {
        let port = 31415;
        let mut chat = sample();
        chat.title = "Export test".into();
        // A real picture: the router checks it.
        chat.messages[0]["images"] = json!([
            "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7"
        ]);
        let file = as_json(&[chat.clone()]);
        let bring = || super::import(port, Cursor::new(file.clone().into_bytes()));
        let first = bring();
        let listed = crate::ai_chats::list(port).unwrap();
        let id = listed.iter().find(|c| c.title == "Export test").unwrap().id;
        let again = bring();
        let out = super::export(port, Some(id), Form::Json, &words());
        crate::ai_chats::remove(port, id).unwrap();
        let brought = |new, known| {
            Ok(Brought {
                new,
                known,
                refused: 0,
            })
        };
        assert_eq!((first, again), (brought(1, 0), brought(0, 1)));
        let (text, count) = out.unwrap();
        let back = from(&text).unwrap();
        assert_eq!((count, &back[0].messages), (1, &chat.messages));
    }
}
