//! The sharing gateway: an address for haskone AI that other devices on the
//! network can reach, with a sharing key of their own (`share::Store`).
//!
//! It always listens on 127.0.0.1, where the dashboard manages the keys
//! (`/haskone/share…`, for this PC only), and, while sharing is on, on
//! this PC's private network address too. It tells who asks by the
//! connection's address: this PC is sent to the full dashboard, another
//! device gets the guest page (chat with the assistant, and its own key's
//! usage and limits). Requests to `/v1/…` with a sharing key go to the
//! router with the router's own key in its place, and their requests and
//! tokens are counted against the key's limits.
//!
//! One request per connection, each on a thread of its own. Addresses and
//! keys never go into the output.

use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use super::http::{self, Request};
use super::{NewKey, Refusal, Store, firewall, hash};

/// The guest page, for devices other than this PC.
const GUEST: &str = include_str!("guest.html");

/// The guest page with the brand's names and accent filled in.
fn guest_page() -> String {
    use haskone_brand::{ACCENT_DARK, ACCENT_LIGHT, ON_ACCENT_DARK, ON_ACCENT_LIGHT};
    GUEST
        .replace("__PRODUCT__", haskone_brand::PRODUCT_NAME)
        .replace("__AI__", haskone_brand::AI_NAME)
        .replace("__ACCENT_LIGHT__", ACCENT_LIGHT)
        .replace("__ON_ACCENT_LIGHT__", ON_ACCENT_LIGHT)
        .replace("__ACCENT_DARK__", ACCENT_DARK)
        .replace("__ON_ACCENT_DARK__", ON_ACCENT_DARK)
}

/// How the gateway is set up.
pub struct Config {
    /// The stack's data folder (`data/`).
    pub data: PathBuf,
    /// The router's port on 127.0.0.1.
    pub router: u16,
    /// The program that runs the gateway, for the firewall rule.
    pub program: PathBuf,
    /// The local time's offset from UTC, in seconds: a key's day starts at
    /// local midnight.
    pub offset: i64,
}

struct State {
    config: Config,
    store: Mutex<Store>,
    /// The router's own key, read once and again when it is refused.
    router_key: Mutex<Option<String>>,
    /// The network listener while sharing is on: its address and its stop.
    network: Mutex<Option<(IpAddr, Arc<AtomicBool>)>>,
}

/// A running gateway; it stops when this is dropped.
pub struct Gateway {
    state: Arc<State>,
    stop: Arc<AtomicBool>,
}

impl Drop for Gateway {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some((_, stop)) = self
            .state
            .network
            .lock()
            .map(|mut n| n.take())
            .ok()
            .flatten()
        {
            stop.store(true, Ordering::Relaxed);
        }
    }
}

impl Gateway {
    /// Whether sharing on the network is on now.
    pub fn sharing(&self) -> bool {
        self.state.network.lock().is_ok_and(|n| n.is_some())
    }
}

/// Starts the gateway: on 127.0.0.1, and on the network when sharing was
/// left on (the firewall rule is already there then).
pub fn start(config: Config) -> io::Result<Gateway> {
    let store = Store::load(&config.data);
    let port = store.port();
    let state = Arc::new(State {
        config,
        store: Mutex::new(store),
        router_key: Mutex::new(None),
        network: Mutex::new(None),
    });
    let stop = Arc::new(AtomicBool::new(false));
    let local = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    serve(local, Arc::clone(&state), Arc::clone(&stop));
    let on = state.store.lock().is_ok_and(|s| s.on);
    if on && let Err(e) = open_network(&state) {
        println!("Sharing could not start on the network: {e}");
    }
    Ok(Gateway { state, stop })
}

fn serve(listener: TcpListener, state: Arc<State>, stop: Arc<AtomicBool>) {
    let _ = listener.set_nonblocking(true);
    std::thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, peer)) => {
                    let state = Arc::clone(&state);
                    std::thread::spawn(move || {
                        let _ = stream.set_nonblocking(false);
                        let _ = handle(stream, peer, &state);
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(_) => std::thread::sleep(Duration::from_millis(250)),
            }
        }
    });
}

/// This PC's address on its private network: the one its default route
/// leaves from (no packet is sent to find it).
pub fn network_address() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if ip.is_private() => Some(ip),
        _ => None,
    }
}

fn open_network(state: &Arc<State>) -> Result<IpAddr, String> {
    let mut network = state.network.lock().map_err(|_| "busy")?;
    if let Some((ip, _)) = network.as_ref() {
        return Ok(*ip);
    }
    let ip = network_address().ok_or("this PC has no private network address")?;
    let port = state.store.lock().map_err(|_| "busy")?.port();
    let listener =
        TcpListener::bind((ip, port)).map_err(|e| format!("cannot listen on port {port}: {e}"))?;
    let stop = Arc::new(AtomicBool::new(false));
    serve(listener, Arc::clone(state), Arc::clone(&stop));
    *network = Some((IpAddr::V4(ip), stop));
    Ok(IpAddr::V4(ip))
}

fn close_network(state: &State) {
    if let Some((_, stop)) = state.network.lock().ok().and_then(|mut n| n.take()) {
        stop.store(true, Ordering::Relaxed);
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn day(state: &State, now: u64) -> i64 {
    (now as i64 + state.config.offset).div_euclid(86_400)
}

/// Whether `peer` is this PC: the loopback, or the address the network
/// listener is on.
fn is_host(state: &State, peer: &SocketAddr) -> bool {
    peer.ip().is_loopback()
        || state
            .network
            .lock()
            .ok()
            .and_then(|n| n.as_ref().map(|(ip, _)| *ip))
            .is_some_and(|ip| ip == peer.ip())
}

fn handle(mut stream: TcpStream, peer: SocketAddr, state: &Arc<State>) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    stream.set_write_timeout(Some(Duration::from_secs(30)))?;
    let request = match http::read(&mut stream) {
        Ok(request) => request,
        Err(_) => return http::error(&mut stream, 400, &[], "The request could not be read."),
    };
    let host = is_host(state, &peer);
    let path = request.path().to_owned();
    if path.starts_with("/v1/") || path == "/v1" {
        return proxy(stream, &request, peer, state);
    }
    if path.starts_with("/haskone/share") {
        return admin(&mut stream, &request, peer, state);
    }
    match (request.method.as_str(), path.as_str()) {
        ("OPTIONS", _) => http::answer(&mut stream, 204, "text/plain", &open_cors(), b""),
        ("GET", "/haskone/whoami") => http::json(
            &mut stream,
            200,
            &open_cors(),
            &json!({
                "host": host,
                "product": haskone_brand::PRODUCT_NAME,
                "ai": haskone_brand::AI_NAME,
                "dashboard": host.then(|| format!("http://127.0.0.1:{}/", state.config.router)),
            }),
        ),
        ("GET", "/haskone/me") => me(&mut stream, &request, state),
        ("GET", _) if host => {
            let to = format!("http://127.0.0.1:{}/", state.config.router);
            http::answer(&mut stream, 302, "text/plain", &[("Location", &to)], b"")
        }
        ("GET", "/" | "/index.html") => {
            let page = guest_page();
            http::answer(
                &mut stream,
                200,
                "text/html; charset=utf-8",
                &[(
                    "Content-Security-Policy",
                    "default-src 'self'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src 'self' data:",
                )],
                page.as_bytes(),
            )
        }
        _ => http::error(&mut stream, 404, &[], "Not found."),
    }
}

/// Any web page may call the OpenAI-style address and ask who it is: a key
/// is still needed for anything else.
fn open_cors() -> Vec<(&'static str, &'static str)> {
    vec![
        ("Access-Control-Allow-Origin", "*"),
        (
            "Access-Control-Allow-Headers",
            "authorization, content-type, x-api-key",
        ),
        ("Access-Control-Allow-Methods", "GET, POST, OPTIONS"),
    ]
}

/// The key a device asks with, and its entry's public view.
fn me(stream: &mut TcpStream, request: &Request, state: &State) -> io::Result<()> {
    let Some(key) = request.bearer() else {
        return http::error(stream, 401, &open_cors(), "Enter your sharing key.");
    };
    let now = now();
    let mut store = state.store.lock().map_err(|_| io::Error::other("busy"))?;
    let entry = match store.check(key, now, day(state, now)) {
        Ok(entry) => Ok(view(entry, false)),
        // A key at its limit, or ended, may still read its usage.
        Err(Refusal::Requests | Refusal::Tokens | Refusal::Expired) => {
            let hashed = hash(key);
            Ok(store
                .keys
                .iter()
                .find(|k| k.hash == hashed)
                .map(|k| view(k, false))
                .unwrap_or(Value::Null))
        }
        Err(refusal) => Err(refusal),
    };
    drop(store);
    match entry {
        Ok(view) => http::json(stream, 200, &open_cors(), &view),
        Err(refusal) => {
            let (status, message) = refusal.answer();
            http::error(stream, status, &open_cors(), message)
        }
    }
}

/// A key as the dashboard (`full`) or its own device sees it: never its hash.
fn view(key: &super::Key, full: bool) -> Value {
    let mut out = json!({
        "id": key.id,
        "name": key.name,
        "ends": key.ends,
        "made": key.made,
        "expires": key.expires,
        "requestsPerDay": key.requests_per_day,
        "tokensPerDay": key.tokens_per_day,
        "revoked": key.revoked,
        "usage": {
            "requestsToday": key.usage.requests_today,
            "tokensToday": key.usage.tokens_today,
            "requests": key.usage.requests,
            "tokens": key.usage.tokens,
            "lastSeen": key.usage.last_seen,
        },
    });
    if full {
        out["usage"]["lastAddress"] = json!(key.usage.last_address);
        out["usage"]["addresses"] = json!(key.usage.addresses);
    }
    out
}

/// The dashboard's own origins: the only pages that may manage keys.
fn dashboard_origin(state: &State, origin: &str) -> bool {
    let router = state.config.router;
    origin == format!("http://127.0.0.1:{router}") || origin == format!("http://localhost:{router}")
}

fn admin(
    stream: &mut TcpStream,
    request: &Request,
    peer: SocketAddr,
    state: &Arc<State>,
) -> io::Result<()> {
    // This PC only, by its loopback address and name (a page elsewhere
    // cannot reach it through a name that points here), and from the
    // dashboard's pages or from no page at all.
    let port = state
        .store
        .lock()
        .map(|s| s.port())
        .unwrap_or(super::DEFAULT_PORT);
    let host_ok = request
        .header("host")
        .is_some_and(|h| h == format!("127.0.0.1:{port}") || h == format!("localhost:{port}"));
    let origin = request.header("origin");
    if !peer.ip().is_loopback() || !host_ok || origin.is_some_and(|o| !dashboard_origin(state, o)) {
        return http::error(
            stream,
            403,
            &[],
            "Sharing is managed on the PC that shares.",
        );
    }
    let allow = origin.unwrap_or("").to_owned();
    let cors: Vec<(&str, &str)> = if allow.is_empty() {
        Vec::new()
    } else {
        vec![
            ("Access-Control-Allow-Origin", allow.as_str()),
            ("Access-Control-Allow-Headers", "content-type"),
            ("Access-Control-Allow-Methods", "GET, POST, DELETE, OPTIONS"),
            ("Vary", "Origin"),
        ]
    };
    let parts: Vec<&str> = request
        .path()
        .trim_start_matches("/haskone/share")
        .split('/')
        .filter(|p| !p.is_empty())
        .collect();
    let fail = |stream: &mut TcpStream, status: u16, message: &str| {
        http::error(stream, status, &cors, message)
    };
    let now = now();
    let today = day(state, now);
    match (request.method.as_str(), parts.as_slice()) {
        ("OPTIONS", _) => http::answer(stream, 204, "text/plain", &cors, b""),
        ("GET", []) => http::json(stream, 200, &cors, &overview(state, today)),
        ("POST", ["keys"]) => {
            let asked: NewKey = serde_json::from_slice(&request.body).unwrap_or_default();
            let mut random = [0u8; 32];
            if getrandom::fill(&mut random).is_err() {
                return fail(stream, 500, "The system gave no randomness for a key.");
            }
            let mut store = state.store.lock().map_err(|_| io::Error::other("busy"))?;
            let (key, entry) = store.make(&asked, &random, now);
            let saved = store.save(&state.config.data);
            drop(store);
            match saved {
                Ok(()) => http::json(
                    stream,
                    200,
                    &cors,
                    &json!({ "key": key, "entry": view(&entry, true) }),
                ),
                Err(e) => fail(stream, 500, &e),
            }
        }
        ("POST", ["keys", id, action @ ("revoke" | "restore")]) => {
            let mut store = state.store.lock().map_err(|_| io::Error::other("busy"))?;
            let Some(entry) = store.find_mut(id) else {
                drop(store);
                return fail(stream, 404, "No such key.");
            };
            entry.revoked = *action == "revoke";
            let saved = store.save(&state.config.data);
            drop(store);
            match saved {
                Ok(()) => http::json(stream, 200, &cors, &overview(state, today)),
                Err(e) => fail(stream, 500, &e),
            }
        }
        ("DELETE", ["keys", id]) => {
            let mut store = state.store.lock().map_err(|_| io::Error::other("busy"))?;
            let removed = store.remove(id);
            let saved = store.save(&state.config.data);
            drop(store);
            match (removed, saved) {
                (false, _) => fail(stream, 404, "No such key."),
                (true, Ok(())) => http::json(stream, 200, &cors, &overview(state, today)),
                (true, Err(e)) => fail(stream, 500, &e),
            }
        }
        ("POST", ["on"]) => match turn_on(state) {
            Ok(()) => http::json(stream, 200, &cors, &overview(state, today)),
            Err(e) => fail(stream, 409, &e),
        },
        ("POST", ["off"]) => {
            close_network(state);
            let mut store = state.store.lock().map_err(|_| io::Error::other("busy"))?;
            store.on = false;
            let saved = store.save(&state.config.data);
            drop(store);
            match saved {
                Ok(()) => http::json(stream, 200, &cors, &overview(state, today)),
                Err(e) => fail(stream, 500, &e),
            }
        }
        _ => fail(stream, 404, "Not found."),
    }
}

/// Turns sharing on: the firewall rule first (the system asks the owner),
/// then the network listener.
fn turn_on(state: &Arc<State>) -> Result<(), String> {
    let (has_rule, port) = {
        let store = state.store.lock().map_err(|_| "busy")?;
        (store.firewall, store.port())
    };
    if network_address().is_none() {
        return Err("This PC is not on a private network, so there is nothing to share on.".into());
    }
    if !has_rule {
        let platform = haskone_platform::current();
        firewall::add(platform.as_ref(), &state.config.program, port)?;
        let mut store = state.store.lock().map_err(|_| "busy")?;
        store.firewall = true;
        store.save(&state.config.data)?;
    }
    open_network(state)?;
    let mut store = state.store.lock().map_err(|_| "busy")?;
    store.on = true;
    store.save(&state.config.data)
}

fn overview(state: &State, today: i64) -> Value {
    let address = state
        .network
        .lock()
        .ok()
        .and_then(|n| n.as_ref().map(|(ip, _)| *ip));
    let mut store = match state.store.lock() {
        Ok(store) => store,
        Err(_) => return Value::Null,
    };
    store.roll(today);
    let port = store.port();
    // While off, the address it would have, for the page to show.
    let would = address.or_else(|| network_address().map(IpAddr::V4));
    json!({
        "on": address.is_some(),
        "port": port,
        "firewall": store.firewall,
        "address": would.map(|ip| format!("http://{ip}:{port}")),
        "api": would.map(|ip| format!("http://{ip}:{port}/v1")),
        "keys": store.keys.iter().map(|k| view(k, true)).collect::<Vec<_>>(),
    })
}

/// The router's own key: read once, again when `fresh`.
fn router_key(state: &State, fresh: bool) -> Option<String> {
    let mut cached = state.router_key.lock().ok()?;
    if fresh || cached.is_none() {
        *cached = crate::ai_connect::unified_key(state.config.router).ok();
    }
    cached.clone()
}

/// The body to send on: a streamed chat asks for its usage in its last
/// chunk, so the key's tokens can be counted.
fn with_usage(body: &[u8]) -> Vec<u8> {
    let Ok(mut value) = serde_json::from_slice::<Value>(body) else {
        return body.to_vec();
    };
    let Some(object) = value.as_object_mut() else {
        return body.to_vec();
    };
    if object.get("stream").and_then(Value::as_bool) == Some(true)
        && !object.contains_key("stream_options")
    {
        object.insert("stream_options".into(), json!({ "include_usage": true }));
        return serde_json::to_vec(&value).unwrap_or_else(|_| body.to_vec());
    }
    body.to_vec()
}

fn proxy(
    mut stream: TcpStream,
    request: &Request,
    peer: SocketAddr,
    state: &Arc<State>,
) -> io::Result<()> {
    if request.method == "OPTIONS" {
        return http::answer(&mut stream, 204, "text/plain", &open_cors(), b"");
    }
    let Some(key) = request.bearer() else {
        return http::error(
            &mut stream,
            401,
            &open_cors(),
            "A sharing key is needed: ask the owner of this PC for one.",
        );
    };
    let now = now();
    let today = day(state, now);
    let hashed = {
        let mut store = state.store.lock().map_err(|_| io::Error::other("busy"))?;
        match store.check(key, now, today) {
            Ok(entry) => entry.hash.clone(),
            Err(refusal) => {
                drop(store);
                let (status, message) = refusal.answer();
                return http::error(&mut stream, status, &open_cors(), message);
            }
        }
    };
    let body = with_usage(&request.body);
    let mut fresh = false;
    let (mut upstream, head, rest) = loop {
        let Some(router_key) = router_key(state, fresh) else {
            return http::error(
                &mut stream,
                502,
                &open_cors(),
                "The AI router is not running on the shared PC.",
            );
        };
        let Ok(mut upstream) = send_upstream(state.config.router, request, &router_key, &body)
        else {
            return http::error(
                &mut stream,
                502,
                &open_cors(),
                "The AI router did not answer.",
            );
        };
        let (head, rest) = read_head(&mut upstream)?;
        // The router's key changed (made again in the dashboard): read
        // it again, once.
        if status_of(&head) == Some(401) && !fresh {
            fresh = true;
            continue;
        }
        break (upstream, head, rest);
    };
    let ok = status_of(&head).is_some_and(|s| (200..300).contains(&s));
    stream.write_all(&with_cors(&head))?;
    stream.write_all(&rest)?;
    // The answer goes on as it comes; its last part is kept to read the
    // tokens it used.
    let mut tail: Vec<u8> = rest;
    let mut chunk = [0u8; 16 * 1024];
    loop {
        let read = match upstream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        if stream.write_all(&chunk[..read]).is_err() {
            break;
        }
        tail.extend_from_slice(&chunk[..read]);
        if tail.len() > 128 * 1024 {
            tail.drain(..tail.len() - 64 * 1024);
        }
    }
    let _ = stream.flush();
    if ok {
        let tokens = super::tokens_in(&String::from_utf8_lossy(&tail));
        if let Ok(mut store) = state.store.lock() {
            store.count(&hashed, tokens, &peer.ip().to_string(), now, today);
            let _ = store.save(&state.config.data);
        }
    }
    Ok(())
}

fn send_upstream(port: u16, request: &Request, key: &str, body: &[u8]) -> io::Result<TcpStream> {
    let mut upstream = TcpStream::connect_timeout(
        &SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        Duration::from_secs(2),
    )?;
    // A long answer from a slow model may take minutes.
    upstream.set_read_timeout(Some(Duration::from_secs(600)))?;
    upstream.set_write_timeout(Some(Duration::from_secs(30)))?;
    let mut head = format!(
        "{} {} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {key}\r\nContent-Length: {}\r\nConnection: close\r\n",
        request.method,
        request.target,
        body.len()
    );
    for name in ["content-type", "accept", "accept-language", "user-agent"] {
        if let Some(value) = request.header(name) {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
    }
    head.push_str("\r\n");
    upstream.write_all(head.as_bytes())?;
    upstream.write_all(body)?;
    Ok(upstream)
}

/// The answer's head, and what came after it in the same reads.
fn read_head(upstream: &mut TcpStream) -> io::Result<(Vec<u8>, Vec<u8>)> {
    let mut raw = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        if let Some(at) = http::find(&raw, b"\r\n\r\n") {
            let rest = raw.split_off(at + 4);
            return Ok((raw, rest));
        }
        if raw.len() > http::MOST_HEAD {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "answer head too large",
            ));
        }
        let read = upstream.read(&mut chunk)?;
        if read == 0 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "no answer"));
        }
        raw.extend_from_slice(&chunk[..read]);
    }
}

fn status_of(head: &[u8]) -> Option<u16> {
    std::str::from_utf8(head)
        .ok()?
        .split(' ')
        .nth(1)?
        .parse()
        .ok()
}

/// The router's answer head with the gateway's CORS in place of its own.
fn with_cors(head: &[u8]) -> Vec<u8> {
    let text = String::from_utf8_lossy(head);
    let mut out = String::new();
    for line in text.trim_end_matches("\r\n").split("\r\n") {
        if line.to_ascii_lowercase().starts_with("access-control-") {
            continue;
        }
        out.push_str(line);
        out.push_str("\r\n");
    }
    for (name, value) in open_cors() {
        out.push_str(&format!("{name}: {value}\r\n"));
    }
    out.push_str("\r\n");
    out.into_bytes()
}

#[cfg(test)]
mod end_to_end {
    use super::{Config, start};
    use crate::share::http;
    use crate::share::{NewKey, Store};
    use std::io::{Read, Write};
    use std::net::{Ipv4Addr, TcpListener, TcpStream};
    use std::path::PathBuf;

    const ROUTER_KEY: &str = "sk-router-secret";

    /// A router that signs in, gives its key and answers chats made with it.
    fn fake_router() -> u16 {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut stream = stream;
                let Ok(request) = http::read(&mut stream) else {
                    continue;
                };
                let (status, body) = match request.path() {
                    "/api/auth/desktop-session" => (200, r#"{"token":"session"}"#.to_owned()),
                    "/api/settings/api-key" => (200, format!(r#"{{"apiKey":"{ROUTER_KEY}"}}"#)),
                    "/api/auth/logout" => (200, "{}".to_owned()),
                    "/v1/chat/completions" if request.bearer() == Some(ROUTER_KEY) => (
                        200,
                        r#"{"choices":[{"message":{"content":"hi"}}],"usage":{"total_tokens":42}}"#
                            .to_owned(),
                    ),
                    _ => (401, "{}".to_owned()),
                };
                let _ = http::answer(
                    &mut stream,
                    status,
                    "application/json",
                    &[],
                    body.as_bytes(),
                );
            }
        });
        port
    }

    fn free_port() -> u16 {
        TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    }

    fn call(port: u16, head: &str, body: &str) -> String {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        let request = format!(
            "{head}\r\nHost: 127.0.0.1:{port}\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).unwrap();
        let mut out = String::new();
        stream.read_to_string(&mut out).unwrap();
        out
    }

    #[test]
    fn a_sharing_key_reaches_the_router_and_is_counted() {
        let data =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/share-gateway-test");
        let _ = std::fs::remove_dir_all(&data);
        let port = free_port();
        let mut store = Store {
            port: Some(port),
            ..Store::default()
        };
        let (key, _) = store.make(
            &NewKey {
                name: "Room 12".into(),
                requests_per_day: Some(1),
                ..NewKey::default()
            },
            &[3; 32],
            0,
        );
        store.save(&data).unwrap();
        let router = fake_router();
        let _gateway = start(Config {
            data: data.clone(),
            router,
            program: PathBuf::new(),
            offset: 0,
        })
        .unwrap();

        let chat = format!(
            "POST /v1/chat/completions HTTP/1.1\r\nAuthorization: Bearer {key}\r\nContent-Type: application/json"
        );
        let answer = call(port, &chat, r#"{"model":"auto","messages":[]}"#);
        assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
        assert!(answer.contains("\"hi\""));
        // The router's key never reaches the device.
        assert!(!answer.contains(ROUTER_KEY));
        let saved = Store::load(&data);
        assert_eq!(
            (saved.keys[0].usage.requests, saved.keys[0].usage.tokens),
            (1, 42)
        );
        assert_eq!(
            saved.keys[0].usage.last_address.as_deref(),
            Some("127.0.0.1")
        );

        // Its one request a day is used.
        assert!(call(port, &chat, "{}").starts_with("HTTP/1.1 429"));
        let wrong = "POST /v1/chat/completions HTTP/1.1\r\nAuthorization: Bearer sk-nope";
        assert!(call(port, wrong, "{}").starts_with("HTTP/1.1 401"));
        assert!(call(port, "POST /v1/chat/completions HTTP/1.1", "{}").starts_with("HTTP/1.1 401"));

        // The keys are managed from this PC's dashboard only.
        let listed = call(port, "GET /haskone/share HTTP/1.1", "");
        assert!(listed.starts_with("HTTP/1.1 200"), "{listed}");
        assert!(listed.contains("Room 12") && !listed.contains(&saved.keys[0].hash));
        let elsewhere = call(
            port,
            "GET /haskone/share HTTP/1.1\r\nOrigin: http://example.com",
            "",
        );
        assert!(elsewhere.starts_with("HTTP/1.1 403"));
        let dashboard = call(
            port,
            &format!("GET /haskone/share HTTP/1.1\r\nOrigin: http://127.0.0.1:{router}"),
            "",
        );
        assert!(dashboard.contains(&format!(
            "Access-Control-Allow-Origin: http://127.0.0.1:{router}"
        )));

        // This PC is sent to the full dashboard.
        let home = call(port, "GET / HTTP/1.1", "");
        assert!(home.starts_with("HTTP/1.1 302"));
        assert!(home.contains(&format!("Location: http://127.0.0.1:{router}/")));
        assert!(call(port, "GET /haskone/whoami HTTP/1.1", "").contains("\"host\":true"));
    }

    /// The firewall rule's settings, read back through PowerShell as JSON.
    fn rule_as_json() -> serde_json::Value {
        let script = format!(
            "$r = Get-NetFirewallRule -DisplayName '{}' -ErrorAction SilentlyContinue | Select-Object -First 1\n\
             if (-not $r) {{ 'null'; exit }}\n\
             [pscustomobject]@{{ enabled = [string]$r.Enabled; direction = [string]$r.Direction; action = [string]$r.Action; \
             profile = [string]$r.Profile; port = [string]($r | Get-NetFirewallPortFilter).LocalPort; \
             protocol = [string]($r | Get-NetFirewallPortFilter).Protocol; program = [string]($r | Get-NetFirewallApplicationFilter).Program; \
             count = @(Get-NetFirewallRule -DisplayName '{}').Count }} | ConvertTo-Json -Compress",
            crate::share::firewall::RULE,
            crate::share::firewall::RULE
        );
        let out = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-EncodedCommand"])
            .arg(crate::share::firewall::encoded(&script))
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        let json = text
            .lines()
            .rev()
            .find(|l| l.starts_with('{') || l.trim() == "null")
            .unwrap_or("null");
        serde_json::from_str(json.trim()).unwrap()
    }

    fn remove_rule() {
        let script = format!(
            "Get-NetFirewallRule -DisplayName '{}' -ErrorAction SilentlyContinue | Remove-NetFirewallRule",
            crate::share::firewall::RULE
        );
        let _ = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-EncodedCommand"])
            .arg(crate::share::firewall::encoded(&script))
            .status();
    }

    /// Turning sharing on adds the firewall rule (on a disposable machine
    /// that runs as administrator with UAC off, the elevation asks nothing),
    /// for this program, the gateway's port and private networks only; the
    /// gateway then answers on the network address, and turning it off
    /// closes that address. Changes the firewall: nightly runner only.
    #[test]
    #[ignore = "changes the firewall; disposable machine only (scripts/live-tests.mjs)"]
    fn sharing_adds_the_firewall_rule_and_opens_the_network_address() {
        assert_eq!(
            std::env::var("ARGUS_DISPOSABLE_MACHINE").as_deref(),
            Ok("1"),
            "changes the firewall: run on a disposable machine"
        );
        let Some(ip) = super::network_address() else {
            panic!("this machine has no private network address to share on");
        };
        remove_rule();
        let data =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/share-firewall-test");
        let _ = std::fs::remove_dir_all(&data);
        let port = free_port();
        let mut store = Store {
            port: Some(port),
            ..Store::default()
        };
        let (key, _) = store.make(&NewKey::default(), &[5; 32], 0);
        store.save(&data).unwrap();
        let program = std::env::current_exe().unwrap();
        let router = fake_router();
        let _gateway = start(Config {
            data: data.clone(),
            router,
            program: program.clone(),
            offset: 0,
        })
        .unwrap();

        let on = call(port, "POST /haskone/share/on HTTP/1.1", "");
        println!("turn on: {}", on.lines().last().unwrap_or(""));
        assert!(on.starts_with("HTTP/1.1 200"), "{on}");
        assert!(
            on.contains("\"on\":true") && on.contains("\"firewall\":true"),
            "{on}"
        );

        let rule = rule_as_json();
        println!("rule: {rule}");
        assert_eq!(rule["count"], 1, "one rule");
        assert_eq!(rule["enabled"], "True");
        assert_eq!(rule["direction"], "Inbound");
        assert_eq!(rule["action"], "Allow");
        assert_eq!(rule["profile"], "Private");
        assert_eq!(rule["protocol"], "TCP");
        assert_eq!(rule["port"], port.to_string());
        assert!(
            rule["program"]
                .as_str()
                .is_some_and(|p| p.eq_ignore_ascii_case(&program.to_string_lossy())),
            "{rule}"
        );

        // The network address answers a sharing key like the loopback does.
        let mut stream = TcpStream::connect((ip, port)).unwrap();
        let body = r#"{"model":"auto","messages":[]}"#;
        let request = format!(
            "POST /v1/chat/completions HTTP/1.1\r\nHost: {ip}:{port}\r\nAuthorization: Bearer {key}\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");

        // Turned on again, it does not ask again or add a second rule.
        assert!(call(port, "POST /haskone/share/off HTTP/1.1", "").starts_with("HTTP/1.1 200"));
        std::thread::sleep(std::time::Duration::from_millis(400));
        assert!(
            TcpStream::connect((ip, port)).is_err(),
            "the network address is closed"
        );
        assert!(call(port, "POST /haskone/share/on HTTP/1.1", "").starts_with("HTTP/1.1 200"));
        assert_eq!(rule_as_json()["count"], 1);
        assert!(call(port, "POST /haskone/share/off HTTP/1.1", "").starts_with("HTTP/1.1 200"));
        remove_rule();
    }
}

#[cfg(test)]
mod tests {
    use super::{guest_page, status_of, with_cors, with_usage};

    #[test]
    fn the_guest_page_takes_the_brands_names_and_accent() {
        let page = guest_page();
        assert!(!page.contains("__"), "a placeholder was left unfilled");
        assert!(page.contains(&format!("--accent:{};", haskone_brand::ACCENT_LIGHT)));
        assert!(page.contains(&format!("--accent:{};", haskone_brand::ACCENT_DARK)));
    }

    #[test]
    fn a_streamed_chat_asks_for_its_usage() {
        let body = br#"{"model":"auto","stream":true,"messages":[]}"#;
        let sent: serde_json::Value = serde_json::from_slice(&with_usage(body)).unwrap();
        assert_eq!(sent["stream_options"]["include_usage"], true);
        let plain = br#"{"model":"auto","messages":[]}"#;
        assert_eq!(with_usage(plain), plain.to_vec());
        assert_eq!(with_usage(b"not json"), b"not json".to_vec());
    }

    #[test]
    fn the_answer_head_keeps_its_status_and_gets_open_cors() {
        let head = b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nAccess-Control-Allow-Origin: http://127.0.0.1:31415\r\n\r\n";
        assert_eq!(status_of(head), Some(200));
        let out = String::from_utf8(with_cors(head)).unwrap();
        assert!(out.starts_with("HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n"));
        assert!(out.contains("Access-Control-Allow-Origin: *\r\n"));
        assert!(!out.contains("31415"));
        assert!(out.ends_with("\r\n\r\n"));
    }
}
