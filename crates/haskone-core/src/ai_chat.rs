//! A conversation with a model through the AI router, for the Intelligence
//! page's Chat tab: one question on the router's OpenAI-compatible address
//! with the answer read as it is written. The conversation is the caller's
//! to keep; nothing here is stored or logged.

use std::io::{BufRead, BufReader, ErrorKind, Read};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::ai::asked;

/// A question or an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    /// By the user rather than the model.
    pub user: bool,
    pub text: String,
    /// The pictures with a question, as data URLs.
    pub pictures: Vec<Arc<str>>,
}

/// What the model is sent as the message: its text, or its parts when
/// pictures come with it.
fn content(said: &Said) -> Value {
    if said.pictures.is_empty() {
        return json!(said.text);
    }
    let text = (!said.text.is_empty()).then(|| json!({"type": "text", "text": said.text}));
    let pictures = said
        .pictures
        .iter()
        .map(|p| json!({"type": "image_url", "image_url": {"url": &**p}}));
    text.into_iter().chain(pictures).collect()
}

/// What arrives while an answer is written.
#[derive(Debug, PartialEq, Eq)]
pub enum Part {
    /// The model that answers, as the router names it.
    Model(String),
    Text(String),
}

/// How often the wait for the next part looks whether to stop.
const LOOK: Duration = Duration::from_millis(400);
/// The longest silence: a model may think, or the router try several.
const SILENCE: Duration = Duration::from_secs(180);
/// The most of an answer read.
const MOST: u64 = 16 * 1024 * 1024;

/// Asks `model` (`ai_connect::MODEL` lets the router pick) to go on with
/// `said`. `part` gets each part and says whether to go on.
pub fn ask(
    port: u16,
    key: &str,
    model: &str,
    said: &[Said],
    part: &mut dyn FnMut(Option<Part>) -> bool,
) -> Result<(), String> {
    let messages: Vec<Value> = said
        .iter()
        .map(|s| json!({"role": if s.user { "user" } else { "assistant" }, "content": content(s)}))
        .collect();
    let body = json!({"model": model, "messages": messages, "stream": true}).to_string();
    let path = "/v1/chat/completions";
    let stream = asked(port, "POST", path, Some(key), Some(&body), LOOK)
        .ok_or("the AI router does not answer; start the local server")?;
    let mut lines = Lines {
        from: BufReader::new(stream.take(MOST)),
        line: Vec::new(),
    };
    let mut wait = |lines: &mut Lines| lines.next(&mut || part(None));
    let first = wait(&mut lines)?.ok_or("the AI router gave no answer")?;
    let status: u16 = first
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    while wait(&mut lines)?.is_some_and(|line| !line.is_empty()) {}
    if status != 200 {
        let mut body = String::new();
        while let Some(line) = wait(&mut lines)? {
            body.push_str(&line);
            body.push('\n');
        }
        let answer = crate::ai::Answer { status, body };
        return Err(crate::ai_router::refused(&answer).unwrap_or_default());
    }
    let mut named = false;
    while let Some(line) = lines.next(&mut || part(None))? {
        let Some(data) = line.strip_prefix("data:").map(str::trim) else {
            continue;
        };
        if data == "[DONE]" {
            break;
        }
        for piece in read(data, &mut named)? {
            if !part(Some(piece)) {
                return Ok(());
            }
        }
    }
    Ok(())
}

/// One event of the answer.
fn read(data: &str, named: &mut bool) -> Result<Vec<Part>, String> {
    let Ok(event) = serde_json::from_str::<Value>(data) else {
        return Ok(Vec::new());
    };
    if let Some(error) = event.get("error").filter(|e| !e.is_null()) {
        let text = error["message"].as_str().or_else(|| error.as_str());
        return Err(text.unwrap_or("the answer broke off").to_owned());
    }
    let mut parts = Vec::new();
    if !*named && let Some(model) = event["model"].as_str().filter(|m| !m.is_empty()) {
        *named = true;
        parts.push(Part::Model(model.to_owned()));
    }
    let text = event["choices"][0]["delta"]["content"].as_str();
    if let Some(text) = text.filter(|t| !t.is_empty()) {
        parts.push(Part::Text(text.to_owned()));
    }
    Ok(parts)
}

struct Lines {
    from: BufReader<std::io::Take<TcpStream>>,
    line: Vec<u8>,
}

impl Lines {
    /// The next line without its end; none at the end, or when `go_on`
    /// says to stop. It is asked at least every [`LOOK`].
    fn next(&mut self, go_on: &mut dyn FnMut() -> bool) -> Result<Option<String>, String> {
        let since = Instant::now();
        loop {
            // What came before a pause stays in `line`.
            match self.from.read_until(b'\n', &mut self.line) {
                Ok(0) if self.line.is_empty() => return Ok(None),
                Ok(_) => {
                    let line = String::from_utf8_lossy(&self.line);
                    let line = line.trim_end_matches(['\r', '\n']).to_owned();
                    self.line.clear();
                    return Ok(Some(line));
                }
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                    if !go_on() {
                        return Ok(None);
                    }
                    if since.elapsed() > SILENCE {
                        return Err("the model did not answer in time".to_owned());
                    }
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(_) => return Err("the answer broke off".to_owned()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Part, Said, ask, content, read};
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    /// A server for one request, which answers in `parts` with a pause
    /// between them.
    fn server(parts: Vec<&'static str>) -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut seen = [0; 4096];
            let _ = stream.read(&mut seen);
            for part in parts {
                if stream.write_all(part.as_bytes()).is_err() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(500));
            }
        });
        port
    }

    fn question() -> Vec<Said> {
        vec![Said {
            user: true,
            text: "Hello".into(),
            pictures: Vec::new(),
        }]
    }

    #[test]
    fn pictures_go_beside_the_text() {
        let mut said = question().remove(0);
        assert_eq!(content(&said), "Hello");
        said.pictures = vec!["data:image/png;base64,AA==".into()];
        let parts = content(&said);
        assert_eq!(parts[0]["text"], "Hello");
        assert_eq!(parts[1]["image_url"]["url"], "data:image/png;base64,AA==");
        said.text.clear();
        assert_eq!(content(&said).as_array().unwrap().len(), 1);
    }

    #[test]
    fn an_answer_arrives_in_parts() {
        // The pause falls inside a line.
        let port = server(vec![
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\ndata: {\"model\":\"m-1\",\"choices\":[{\"delta\":{\"con",
            "tent\":\"Hi\"}}]}\n\ndata: {\"choices\":[{\"delta\":{\"content\":\" there\"}}]}\n\ndata: [DONE]\n\n",
        ]);
        let mut parts = Vec::new();
        ask(port, "key", "auto", &question(), &mut |part| {
            parts.extend(part);
            true
        })
        .unwrap();
        assert_eq!(
            parts,
            [
                Part::Model("m-1".into()),
                Part::Text("Hi".into()),
                Part::Text(" there".into())
            ]
        );
    }

    #[test]
    fn a_refusal_gives_the_routers_words() {
        let port = server(vec![
            "HTTP/1.1 503 Service Unavailable\r\n\r\n{\"error\":{\"message\":\"no model is available\"}}",
        ]);
        let told = ask(port, "key", "auto", &question(), &mut |_| true);
        assert_eq!(told.unwrap_err(), "no model is available");
    }

    #[test]
    fn it_stops_when_told_to() {
        let port = server(vec![
            "HTTP/1.1 200 OK\r\n\r\ndata: {\"choices\":[{\"delta\":{\"content\":\"One\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\"Two\"}}]}\n\n",
        ]);
        let mut texts = Vec::new();
        ask(port, "key", "auto", &question(), &mut |part| {
            let Some(Part::Text(text)) = part else {
                return true;
            };
            texts.push(text);
            false
        })
        .unwrap();
        assert_eq!(texts, ["One"]);
    }

    #[test]
    fn an_error_in_the_stream_is_told() {
        let mut named = false;
        let told = read(r#"{"error":{"message":"quota"}}"#, &mut named);
        assert_eq!(told.unwrap_err(), "quota");
        assert_eq!(read(": ping", &mut named), Ok(Vec::new()));
    }
}
