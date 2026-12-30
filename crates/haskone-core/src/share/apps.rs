//! The builds the owner shares with other devices: each has a port of its
//! own on the network address, so it opens at `/` as it does on this PC and
//! browsers keep its pages apart from the guest page and other builds.
//!
//! A device gets in with its sharing key, from the guest page: that asks for
//! a ticket good for one use, and the build's port takes the ticket for a
//! session cookie. The key itself is never sent to a build, nor is that
//! cookie. Requests go on to the web server on this PC by the build's own
//! `.localhost` name; its addresses in answers become the shared one.

use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::http::{self, Request};

/// The ports of shared builds, one each.
pub const PORTS: std::ops::RangeInclusive<u16> = crate::ports::SHARED_APPS;
/// Where a build's port takes a ticket.
pub const OPEN: &str = "/haskone-open";
const TICKET: Duration = Duration::from_secs(60);
const MOST_TICKETS: usize = 64;
const MOST_SESSIONS: usize = 512;
/// Larger pages go on as they are, their addresses unchanged.
const MOST_TEXT: usize = 8 * 1024 * 1024;

/// A build that is shared, as the store keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct App {
    pub name: String,
    pub port: u16,
}

/// A build that can be shared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Build {
    pub name: String,
    /// Its framework's logo name, if one was found.
    pub kind: Option<&'static str>,
}

/// The web server that serves the builds on this PC.
#[derive(Clone, Debug)]
pub struct Web {
    pub http: u16,
    pub https: Option<u16>,
    /// The local domain besides `.localhost`.
    pub domain: String,
}

/// The first port of [`PORTS`] that no shared build has and `free` accepts.
pub fn next_port(apps: &[App], free: impl Fn(u16) -> bool) -> Option<u16> {
    PORTS
        .into_iter()
        .find(|port| !apps.iter().any(|a| a.port == *port) && free(*port))
}

struct Pass {
    token: String,
    app: String,
    /// The hash of the sharing key it was given for.
    key: String,
    made: Instant,
}

/// Who may open which build: tickets not used yet, and sessions. Kept in
/// memory only; after a restart the guest page opens the build again.
#[derive(Default)]
pub struct Passes {
    tickets: Mutex<Vec<Pass>>,
    sessions: Mutex<Vec<Pass>>,
}

/// 32 random bytes as hex, from the system's source.
fn token() -> Option<String> {
    let mut random = [0u8; 32];
    getrandom::fill(&mut random).ok()?;
    Some(random.iter().map(|b| format!("{b:02x}")).collect())
}

fn keep(list: &Mutex<Vec<Pass>>, app: &str, key: &str, most: usize) -> Option<String> {
    let token = token()?;
    let mut list = list.lock().ok()?;
    if list.len() >= most {
        list.remove(0);
    }
    list.push(Pass {
        token: token.clone(),
        app: app.to_owned(),
        key: key.to_owned(),
        made: Instant::now(),
    });
    Some(token)
}

impl Passes {
    /// A ticket for `app`, for the holder of the key hashed as `key`.
    pub fn ticket(&self, app: &str, key: &str) -> Option<String> {
        keep(&self.tickets, app, key, MOST_TICKETS)
    }

    /// Takes a ticket for a session of the same build and key.
    pub fn redeem(&self, app: &str, ticket: &str) -> Option<String> {
        let pass = {
            let mut tickets = self.tickets.lock().ok()?;
            tickets.retain(|t| t.made.elapsed() < TICKET);
            let at = tickets
                .iter()
                .position(|t| t.token == ticket && t.app == app)?;
            tickets.remove(at)
        };
        keep(&self.sessions, app, &pass.key, MOST_SESSIONS)
    }

    /// The hash of the key a session of `app` was opened with.
    pub fn key_of(&self, app: &str, session: &str) -> Option<String> {
        let sessions = self.sessions.lock().ok()?;
        sessions
            .iter()
            .find(|s| s.token == session && s.app == app)
            .map(|s| s.key.clone())
    }
}

/// Browsers share cookies between the ports of an address. The session's
/// name has the port in it, and so has every cookie of a build that its
/// scripts cannot read, or two builds would sign each other's visitors out.
fn session_name(port: u16) -> String {
    format!("haskone-app-{port}")
}

fn cookies(request: &Request) -> impl Iterator<Item = (&str, &str)> {
    request
        .headers
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case("cookie"))
        .flat_map(|(_, value)| value.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
}

/// The session a request to `port` came with.
pub fn session(request: &Request, port: u16) -> Option<&str> {
    let name = session_name(port);
    cookies(request)
        .find(|(n, _)| *n == name)
        .map(|(_, value)| value)
}

/// The `Set-Cookie` that starts a session.
pub fn session_cookie(port: u16, session: &str) -> String {
    format!(
        "{}={session}; Path=/; HttpOnly; SameSite=Lax",
        session_name(port)
    )
}

/// The cookies a build is sent: its own, by their own names.
fn cookies_for(request: &Request, port: u16) -> String {
    let own = format!("app{port}.");
    let foreign = |name: &str| {
        name.starts_with("haskone-app-")
            || name
                .strip_prefix("app")
                .and_then(|rest| rest.split_once('.'))
                .and_then(|(digits, _)| digits.parse().ok())
                .is_some_and(|port: u16| PORTS.contains(&port))
    };
    cookies(request)
        .filter_map(|(name, value)| match name.strip_prefix(&own) {
            Some(name) => Some(format!("{name}={value}")),
            None if foreign(name) => None,
            None => Some(format!("{name}={value}")),
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// A build's `Set-Cookie` as the device gets it: for this address, over
/// HTTP, and by a name of its own when scripts cannot read it.
fn cookie_out(value: &str, port: u16) -> String {
    let mut parts = value.split(';').map(str::trim);
    let first = parts.next().unwrap_or("");
    let rest: Vec<&str> = parts
        .filter(|part| {
            let name = part.split('=').next().unwrap_or("");
            !name.eq_ignore_ascii_case("domain") && !name.eq_ignore_ascii_case("secure")
        })
        .collect();
    let hidden = rest.iter().any(|p| p.eq_ignore_ascii_case("httponly"));
    let mut out = if hidden {
        format!("app{port}.{first}")
    } else {
        first.to_owned()
    };
    for part in rest {
        // Browsers take `SameSite=None` only over HTTPS.
        if !part.eq_ignore_ascii_case("samesite=none") {
            out.push_str("; ");
            out.push_str(part);
        }
    }
    out
}

/// Whether a path names a hidden file or folder (`/.env`, `/.git/config`),
/// also when written with `%2e`. `.well-known` is meant to be read.
pub fn hidden(path: &str) -> bool {
    let mut plain = Vec::with_capacity(path.len());
    let bytes = path.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        let code = (bytes[at] == b'%')
            .then(|| bytes.get(at + 1..at + 3))
            .flatten()
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        plain.push(code.unwrap_or(bytes[at]));
        at += if code.is_some() { 3 } else { 1 };
    }
    plain
        .split(|b| matches!(b, b'/' | b'\\'))
        .any(|part| part.starts_with(b".") && part != b".well-known")
}

/// The addresses a build has on this PC.
fn origins(name: &str, web: &Web) -> Vec<String> {
    let mut out = Vec::new();
    for host in [
        format!("{name}.localhost"),
        format!("{name}.{}", web.domain),
    ] {
        for (scheme, port, usual) in [("http", Some(web.http), 80), ("https", web.https, 443)] {
            match port {
                Some(port) if port == usual => out.push(format!("{scheme}://{host}")),
                Some(port) => out.push(format!("{scheme}://{host}:{port}")),
                None => {}
            }
        }
    }
    out
}

/// `text` with every `from` that is a whole origin replaced: not one that
/// goes on as a longer name or with another port.
fn replaced(text: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = http::find(rest, from) {
        let after = rest.get(at + from.len());
        let longer = after.is_some_and(|b| b.is_ascii_alphanumeric() || b"-.:".contains(b));
        out.extend_from_slice(&rest[..at]);
        out.extend_from_slice(if longer { from } else { to });
        rest = &rest[at + from.len()..];
    }
    out.extend_from_slice(rest);
    out
}

/// A page with the build's addresses on this PC turned into the shared one,
/// also as JSON writes them (`http:\/\/…`).
fn shared_links(text: Vec<u8>, origins: &[String], shared: &str) -> Vec<u8> {
    let json = |origin: &str| origin.replace('/', "\\/");
    origins.iter().fold(text, |text, origin| {
        let text = replaced(&text, origin.as_bytes(), shared.as_bytes());
        replaced(&text, json(origin).as_bytes(), json(shared).as_bytes())
    })
}

/// An address of the build in a header, as the device's browser reaches it.
fn header_out(value: &str, origins: &[String], shared: &str) -> String {
    let text = shared_links(value.as_bytes().to_vec(), origins, shared);
    String::from_utf8(text).unwrap_or_else(|_| value.to_owned())
}

const HOP: [&str; 8] = [
    "connection",
    "keep-alive",
    "proxy-connection",
    "proxy-authorization",
    "te",
    "trailer",
    "upgrade",
    "transfer-encoding",
];

/// The request the web server gets. HTTP/1.0, so that it answers without
/// chunks and closes at the end.
fn request_head(
    request: &Request,
    name: &str,
    web: &Web,
    shared: (IpAddr, u16),
    peer: IpAddr,
) -> String {
    let host = if web.http == 80 {
        format!("{name}.localhost")
    } else {
        format!("{name}.localhost:{}", web.http)
    };
    let (ip, port) = shared;
    let mut head = format!(
        "{} {} HTTP/1.0\r\nHost: {host}\r\nConnection: close\r\nContent-Length: {}\r\n\
         X-Forwarded-For: {peer}\r\nX-Forwarded-Host: {ip}:{port}\r\nX-Forwarded-Proto: http\r\n",
        request.method,
        request.target,
        request.body.len()
    );
    for (name, value) in &request.headers {
        let lower = name.to_ascii_lowercase();
        let ours = ["host", "content-length", "cookie", "accept-encoding"];
        if HOP.contains(&lower.as_str())
            || ours.contains(&lower.as_str())
            || lower.starts_with("x-forwarded-")
            || lower == "forwarded"
        {
            continue;
        }
        // Frameworks compare these with the name they are asked by.
        let value = if lower == "origin" || lower == "referer" {
            value.replacen(&format!("http://{ip}:{port}"), &format!("http://{host}"), 1)
        } else {
            value.clone()
        };
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    let cookies = cookies_for(request, port);
    if !cookies.is_empty() {
        head.push_str(&format!("Cookie: {cookies}\r\n"));
    }
    head.push_str("\r\n");
    head
}

/// The answer's head for the device, and whether its body is text whose
/// addresses are to be changed (its length is then written anew).
fn answer_head(head: &[u8], origins: &[String], shared: &str, port: u16) -> (String, bool) {
    let text = String::from_utf8_lossy(head);
    let mut lines = text.trim_end_matches("\r\n").split("\r\n");
    let status = lines.next().unwrap_or("").to_owned();
    let headers: Vec<(&str, &str)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim(), value.trim()))
        .collect();
    let value = |name: &str| {
        headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.to_ascii_lowercase())
    };
    let kind = value("content-type").unwrap_or_default();
    let words = kind.starts_with("text/") && !kind.starts_with("text/event-stream")
        || ["json", "javascript", "xml"]
            .iter()
            .any(|k| kind.contains(k));
    let code = status.split(' ').nth(1).unwrap_or("");
    let change = words
        && code != "206"
        && value("transfer-encoding").is_none()
        && value("content-encoding").is_none_or(|v| v == "identity");
    let mut out = status.replacen("HTTP/1.0", "HTTP/1.1", 1);
    out.push_str("\r\n");
    for (name, value) in headers {
        let lower = name.to_ascii_lowercase();
        let drop = matches!(
            lower.as_str(),
            "connection" | "keep-alive" | "strict-transport-security" | "upgrade"
        ) || change && lower == "content-length";
        if drop {
            continue;
        }
        let value = match lower.as_str() {
            "set-cookie" => cookie_out(value, port),
            "location"
            | "content-location"
            | "link"
            | "refresh"
            | "content-security-policy"
            | "access-control-allow-origin" => header_out(value, origins, shared),
            _ => value.to_owned(),
        };
        out.push_str(&format!("{name}: {value}\r\n"));
    }
    out.push_str("Connection: close\r\n");
    (out, change)
}

/// Sends a request on to the build and its answer back. `shared` is the
/// address and port the build has on the network.
pub fn forward(
    stream: &mut TcpStream,
    request: &Request,
    name: &str,
    web: &Web,
    shared: (IpAddr, u16),
    peer: IpAddr,
) -> io::Result<()> {
    let gone = |stream: &mut TcpStream| {
        http::error(
            stream,
            502,
            &[],
            "This app does not answer now. Try again in a moment.",
        )
    };
    let server = SocketAddr::from((Ipv4Addr::LOCALHOST, web.http));
    let Ok(mut upstream) = TcpStream::connect_timeout(&server, Duration::from_secs(2)) else {
        return gone(stream);
    };
    upstream.set_read_timeout(Some(Duration::from_secs(300)))?;
    upstream.set_write_timeout(Some(Duration::from_secs(30)))?;
    upstream.write_all(request_head(request, name, web, shared, peer).as_bytes())?;
    upstream.write_all(&request.body)?;
    let Ok((head, mut body)) = super::gateway::read_head(&mut upstream) else {
        return gone(stream);
    };
    let origins = origins(name, web);
    let address = format!("http://{}:{}", shared.0, shared.1);
    let (mut head, change) = answer_head(&head, &origins, &address, shared.1);
    if change {
        Read::by_ref(&mut upstream)
            .take(MOST_TEXT as u64)
            .read_to_end(&mut body)?;
        if body.len() < MOST_TEXT {
            body = shared_links(body, &origins, &address);
            if request.method != "HEAD" {
                head.push_str(&format!("Content-Length: {}\r\n", body.len()));
            }
        }
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    stream.write_all(&body)?;
    io::copy(&mut upstream, stream)?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn web() -> Web {
        Web {
            http: 8080,
            https: Some(443),
            domain: "test".into(),
        }
    }

    fn asked(headers: &[(&str, &str)]) -> Request {
        Request {
            method: "GET".into(),
            target: "/cart?x=1".into(),
            headers: headers
                .iter()
                .map(|(n, v)| ((*n).to_owned(), (*v).to_owned()))
                .collect(),
            body: Vec::new(),
        }
    }

    #[test]
    fn a_ticket_works_once_and_only_for_its_build() {
        let passes = Passes::default();
        let ticket = passes.ticket("shop", "hash").unwrap();
        assert!(passes.redeem("blog", &ticket).is_none());
        let session = passes.redeem("shop", &ticket).unwrap();
        assert!(passes.redeem("shop", &ticket).is_none());
        assert_eq!(passes.key_of("shop", &session).as_deref(), Some("hash"));
        assert!(passes.key_of("blog", &session).is_none());
        assert!(passes.key_of("shop", &ticket).is_none());
    }

    #[test]
    fn hidden_files_are_told_however_they_are_written() {
        for path in [
            "/.env",
            "/a/.git/config",
            "/%2eenv",
            "/a%2f.env",
            "/a\\.env",
            "/../x",
        ] {
            assert!(hidden(path), "{path}");
        }
        for path in ["/", "/a.b/c.js", "/.well-known/x", "/100%", "/%zz"] {
            assert!(!hidden(path), "{path}");
        }
    }

    #[test]
    fn a_build_never_gets_the_session_or_another_builds_cookies() {
        let request = asked(&[(
            "Cookie",
            "haskone-app-31420=s; app31420.PHPSESSID=mine; app31421.PHPSESSID=other; theme=dark; apple.x=1",
        )]);
        assert_eq!(session(&request, 31420), Some("s"));
        assert_eq!(session(&request, 31421), None);
        assert_eq!(
            cookies_for(&request, 31420),
            "PHPSESSID=mine; theme=dark; apple.x=1"
        );
    }

    #[test]
    fn a_builds_cookies_fit_the_shared_address() {
        assert_eq!(
            cookie_out(
                "PHPSESSID=a; path=/; domain=shop.localhost; Secure; HttpOnly",
                31420
            ),
            "app31420.PHPSESSID=a; path=/; HttpOnly"
        );
        // Laravel's scripts read this one by its name.
        assert_eq!(
            cookie_out("XSRF-TOKEN=b; SameSite=None", 31420),
            "XSRF-TOKEN=b"
        );
    }

    #[test]
    fn a_builds_own_addresses_become_the_shared_one() {
        let page = br#"<a href="http://shop.localhost:8080/a">https://shop.test/b {"u":"http:\/\/shop.localhost:8080\/c"} https://shop.test.example http://shop.localhost:80801"#;
        let out = shared_links(
            page.to_vec(),
            &origins("shop", &web()),
            "http://192.0.2.5:31420",
        );
        assert_eq!(
            String::from_utf8(out).unwrap(),
            r#"<a href="http://192.0.2.5:31420/a">http://192.0.2.5:31420/b {"u":"http:\/\/192.0.2.5:31420\/c"} https://shop.test.example http://shop.localhost:80801"#
        );
    }

    #[test]
    fn the_web_server_is_asked_by_the_builds_own_name() {
        let request = asked(&[
            ("Host", "192.0.2.5:31420"),
            ("Origin", "http://192.0.2.5:31420"),
            ("X-Forwarded-For", "127.0.0.1"),
            ("Accept-Encoding", "gzip"),
            ("Accept", "text/html"),
        ]);
        let shared = ("192.0.2.5".parse().unwrap(), 31420);
        let head = request_head(
            &request,
            "shop",
            &web(),
            shared,
            "192.0.2.9".parse().unwrap(),
        );
        assert!(head.starts_with("GET /cart?x=1 HTTP/1.0\r\nHost: shop.localhost:8080\r\n"));
        assert!(head.contains("Origin: http://shop.localhost:8080\r\n"));
        assert!(head.contains("X-Forwarded-For: 192.0.2.9\r\n") && !head.contains("127.0.0.1"));
        assert!(head.contains("Accept: text/html\r\n") && !head.contains("gzip"));
    }

    #[test]
    fn an_answers_head_leads_back_to_the_shared_address() {
        let head = b"HTTP/1.0 302 Found\r\nLocation: https://shop.test/login\r\nContent-Type: text/html\r\nContent-Length: 9\r\nStrict-Transport-Security: max-age=1\r\n\r\n";
        let (out, change) = answer_head(
            head,
            &origins("shop", &web()),
            "http://192.0.2.5:31420",
            31420,
        );
        assert!(change);
        assert!(out.starts_with("HTTP/1.1 302 Found\r\n"));
        assert!(out.contains("Location: http://192.0.2.5:31420/login\r\n"));
        assert!(!out.contains("Content-Length") && !out.contains("Strict"));
        let picture = b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: 9\r\n\r\n";
        let (out, change) = answer_head(picture, &[], "", 31420);
        assert!(!change && out.contains("Content-Length: 9\r\n"));
    }

    #[test]
    fn each_build_has_a_port_of_its_own() {
        let mut apps = Vec::new();
        for _ in PORTS {
            let port = next_port(&apps, |_| true).unwrap();
            apps.push(App {
                name: port.to_string(),
                port,
            });
        }
        assert_eq!(next_port(&apps, |_| true), None);
        assert_eq!(next_port(&[], |port| port != 31420), Some(31421));
    }
}
