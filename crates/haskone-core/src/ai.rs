//! AI gateways running on this computer, for the landing page's AI routing
//! section (phase 2, step 3 of docs/project/network-and-ai.md, read only):
//! FreeLLMAPI, Ollama and LM Studio on their usual ports. Each is asked one
//! or two plain HTTP questions on 127.0.0.1 with short timeouts; nothing is
//! sent that needs a key, and no key or prompt is read.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

use serde::Serialize;

/// A gateway that answered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Gateway {
    /// `freellmapi`, `ollama`, `lmstudio`.
    pub id: &'static str,
    pub name: String,
    /// The project it is built on, when the name is the product's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub based_on: Option<&'static str>,
    pub port: u16,
    /// The OpenAI-compatible base address apps point at.
    pub api: String,
    /// Its own page in the browser, when it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dashboard: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// How many models it offers, when it says without a key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub models: Option<usize>,
    /// Routes between providers (FreeLLMAPI), rather than running models.
    pub router: bool,
}

/// One HTTP answer: the status code and the body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub body: String,
}

/// Asks `path` of the server on 127.0.0.1:`port`; none when nothing
/// listens there or it does not answer in time.
pub type Ask<'a> = dyn Fn(u16, &str) -> Option<Answer> + 'a;

/// The gateways that answer on this computer, through `ask` (see [`ask`]).
pub fn find(ask: &Ask) -> Vec<Gateway> {
    let mut found = Vec::new();
    // FreeLLMAPI: 3001 for a server install, 31415 for the desktop app. Its
    // API needs a key, so its own page tells it apart.
    for port in [3001, 31415] {
        if let Some(home) = ask(port, "/")
            && home.status < 500
            && home.body.to_ascii_lowercase().contains("freellmapi")
        {
            let base = format!("http://127.0.0.1:{port}");
            found.push(Gateway {
                id: "freellmapi",
                name: crate::freellmapi::display_name(),
                based_on: None,
                port,
                api: format!("{base}/v1"),
                dashboard: Some(base),
                version: None,
                models: ask(port, "/v1/models").and_then(|a| openai_models(&a)),
                router: true,
            });
            break;
        }
    }
    if let Some(answer) = ask(11434, "/api/version")
        && let Some(version) = ollama_version(&answer)
    {
        found.push(Gateway {
            id: "ollama",
            name: "Ollama".into(),
            based_on: None,
            port: 11434,
            api: "http://127.0.0.1:11434/v1".into(),
            dashboard: None,
            version: Some(version),
            models: ask(11434, "/api/tags").and_then(|a| ollama_models(&a)),
            router: false,
        });
    }
    if let Some(answer) = ask(1234, "/v1/models")
        && let Some(models) = openai_models(&answer)
    {
        found.push(Gateway {
            id: "lmstudio",
            name: "LM Studio".into(),
            based_on: None,
            port: 1234,
            api: "http://127.0.0.1:1234/v1".into(),
            dashboard: None,
            version: None,
            models: Some(models),
            router: false,
        });
    }
    found
}

fn json(answer: &Answer) -> Option<serde_json::Value> {
    (answer.status == 200)
        .then(|| serde_json::from_str(&answer.body).ok())
        .flatten()
}

/// `{"object":"list","data":[...]}` from an OpenAI-compatible `/v1/models`.
fn openai_models(answer: &Answer) -> Option<usize> {
    json(answer)?.get("data")?.as_array().map(Vec::len)
}

/// `{"version":"0.12.3"}` from Ollama's `/api/version`.
fn ollama_version(answer: &Answer) -> Option<String> {
    let version = json(answer)?.get("version")?.as_str()?.trim().to_owned();
    let plain = !version.is_empty()
        && version.len() <= 32
        && version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-+".contains(c));
    plain.then_some(version)
}

/// `{"models":[...]}` from Ollama's `/api/tags`.
fn ollama_models(answer: &Answer) -> Option<usize> {
    json(answer)?.get("models")?.as_array().map(Vec::len)
}

/// The most of an answer read: model lists stay well under it.
const LIMIT: u64 = 512 * 1024;

/// Asks over HTTP/1.0 on 127.0.0.1 only, with 300 ms to connect and a
/// second to answer.
pub fn ask(port: u16, path: &str) -> Option<Answer> {
    send(port, "GET", path, None, None)
}

/// One request to 127.0.0.1 with an optional bearer token and JSON body,
/// with the same timeouts as [`ask`]. The token is never logged.
pub fn send(
    port: u16,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Option<&str>,
) -> Option<Answer> {
    request(
        port,
        method,
        path,
        token,
        body,
        Duration::from_secs(1),
        LIMIT,
    )
}

/// [`send`] with its own wait for each part of the answer and its own most
/// bytes read, for the long lists and slow checks of the AI router.
pub fn request(
    port: u16,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Option<&str>,
    wait: Duration,
    most: u64,
) -> Option<Answer> {
    let mut raw = Vec::new();
    asked(port, method, path, token, body, wait)?
        .take(most)
        .read_to_end(&mut raw)
        .ok()?;
    parse(&raw)
}

/// Gets a file, such as a picture: its type and its bytes.
pub(crate) fn file(port: u16, path: &str, token: &str, most: u64) -> Option<(String, Vec<u8>)> {
    let mut raw = Vec::new();
    asked(port, "GET", path, Some(token), None, Duration::from_secs(5))?
        .take(most)
        .read_to_end(&mut raw)
        .ok()?;
    parse_file(&raw)
}

fn parse_file(raw: &[u8]) -> Option<(String, Vec<u8>)> {
    let end = raw.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = std::str::from_utf8(&raw[..end]).ok()?;
    if head.split_whitespace().nth(1)? != "200" {
        return None;
    }
    let field = |name: &str| {
        head.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case(name).then(|| value.trim())
        })
    };
    let body = &raw[end + 4..];
    // One that broke off is no file.
    let whole = field("content-length").is_none_or(|n| n.parse() == Ok(body.len()));
    let kind = field("content-type")?.split(';').next()?.trim();
    whole.then(|| (kind.to_owned(), body.to_vec()))
}

/// Sends the request; the answer is read from the connection returned.
pub(crate) fn asked(
    port: u16,
    method: &str,
    path: &str,
    token: Option<&str>,
    body: Option<&str>,
    wait: Duration,
) -> Option<TcpStream> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_millis(300)).ok()?;
    stream.set_read_timeout(Some(wait)).ok()?;
    stream
        .set_write_timeout(Some(Duration::from_secs(1)))
        .ok()?;
    let mut request = format!(
        "{method} {path} HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\nAccept: application/json, text/html\r\nConnection: close\r\n"
    );
    if let Some(token) = token {
        request.push_str(&format!("Authorization: Bearer {token}\r\n"));
    }
    if let Some(body) = body {
        request.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            body.len()
        ));
    }
    request.push_str("\r\n");
    request.push_str(body.unwrap_or(""));
    stream.write_all(request.as_bytes()).ok()?;
    Some(stream)
}

/// The status and body of a plain (not chunked) HTTP answer.
fn parse(raw: &[u8]) -> Option<Answer> {
    let text = String::from_utf8_lossy(raw);
    let (head, body) = text.split_once("\r\n\r\n")?;
    let status = head.split_whitespace().nth(1)?.parse().ok()?;
    let chunked = head.lines().any(|line| {
        let line = line.to_ascii_lowercase();
        line.starts_with("transfer-encoding:") && line.contains("chunked")
    });
    let body = if chunked {
        unchunk(body)
    } else {
        body.to_owned()
    };
    Some(Answer { status, body })
}

/// Joins a chunked body: some servers answer HTTP/1.0 that way regardless.
fn unchunk(body: &str) -> String {
    let mut out = String::new();
    let mut rest = body;
    while let Some((size, after)) = rest.split_once("\r\n") {
        let Ok(size) = usize::from_str_radix(size.split(';').next().unwrap_or("").trim(), 16)
        else {
            break;
        };
        if size == 0 || after.len() < size {
            out.push_str(&after[..size.min(after.len())]);
            break;
        }
        out.push_str(&after[..size]);
        rest = after[size..].trim_start_matches("\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Answer, find, parse, parse_file, unchunk};
    use std::collections::HashMap;

    #[test]
    fn a_file_keeps_its_bytes_and_type() {
        let raw =
            b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: 3\r\n\r\n\xff\x00\x01";
        assert_eq!(
            parse_file(raw),
            Some(("image/png".into(), vec![0xff, 0, 1]))
        );
        assert_eq!(parse_file(&raw[..raw.len() - 1]), None);
        assert_eq!(parse_file(b"HTTP/1.1 404 Not Found\r\n\r\n"), None);
    }

    fn ok(body: &str) -> Answer {
        Answer {
            status: 200,
            body: body.into(),
        }
    }

    #[test]
    fn finds_the_gateways_that_answer() {
        let answers: HashMap<(u16, &str), Answer> = [
            ((31415, "/"), ok("<!doctype html><title>FreeLLMAPI</title>")),
            (
                (31415, "/v1/models"),
                Answer {
                    status: 401,
                    body: "{\"error\":\"unauthorized\"}".into(),
                },
            ),
            ((11434, "/api/version"), ok("{\"version\":\"0.12.3\"}")),
            (
                (11434, "/api/tags"),
                ok("{\"models\":[{\"name\":\"contoso-7b\"},{\"name\":\"fabrikam-3b\"}]}"),
            ),
            // Something else on 1234 that is not an OpenAI model list.
            ((1234, "/v1/models"), ok("<html>not here</html>")),
        ]
        .into_iter()
        .collect();
        let found = find(&|port, path| answers.get(&(port, path)).cloned());
        let ids: Vec<&str> = found.iter().map(|g| g.id).collect();
        assert_eq!(ids, ["freellmapi", "ollama"]);
        assert_eq!(found[0].api, "http://127.0.0.1:31415/v1");
        assert_eq!(
            found[0].dashboard.as_deref(),
            Some("http://127.0.0.1:31415")
        );
        assert_eq!(found[0].models, None);
        assert!(found[0].router);
        assert_eq!(found[0].based_on, None);
        assert!(found[0].name.ends_with(" AI"));
        assert_eq!(found[1].version.as_deref(), Some("0.12.3"));
        assert_eq!(found[1].models, Some(2));
    }

    #[test]
    fn nothing_running_finds_nothing() {
        assert!(find(&|_, _| None).is_empty());
    }

    #[test]
    fn odd_versions_are_left_out() {
        let found = find(&|port, path| match (port, path) {
            (11434, "/api/version") => Some(ok("{\"version\":\"<script>\"}")),
            _ => None,
        });
        assert!(found.is_empty());
    }

    #[test]
    fn reads_plain_and_chunked_answers() {
        let plain =
            parse(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"data\":[]}")
                .unwrap();
        assert_eq!(plain.status, 200);
        assert_eq!(plain.body, "{\"data\":[]}");
        let chunked = parse(
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\n{\"dat\r\n6\r\na\":[]}\r\n0\r\n\r\n",
        )
        .unwrap();
        assert_eq!(chunked.body, "{\"data\":[]}");
        assert_eq!(unchunk("zz\r\n"), "");
        assert!(parse(b"garbage").is_none());
    }
}
