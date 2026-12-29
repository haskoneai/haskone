//! Just enough HTTP/1.1 for the sharing gateway: one request per
//! connection (`Connection: close`), its head read in full, its body by
//! `Content-Length`.

use std::io::{self, Read, Write};

/// The largest request head the gateway reads.
pub const MOST_HEAD: usize = 32 * 1024;
/// The largest request body (a chat with pictures attached fits).
pub const MOST_BODY: usize = 32 * 1024 * 1024;

/// A request's head and body.
#[derive(Debug, Default)]
pub struct Request {
    pub method: String,
    /// The path with its query.
    pub target: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    /// The value of the header `name` (any case).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// The path without its query.
    pub fn path(&self) -> &str {
        self.target.split(['?', '#']).next().unwrap_or("")
    }

    /// The bearer token, from `Authorization` or `x-api-key`.
    pub fn bearer(&self) -> Option<&str> {
        self.header("authorization")
            .and_then(|v| {
                v.strip_prefix("Bearer ")
                    .or_else(|| v.strip_prefix("bearer "))
            })
            .or_else(|| self.header("x-api-key"))
            .map(str::trim)
            .filter(|t| !t.is_empty())
    }
}

/// Reads one request from `stream`.
pub fn read(stream: &mut impl Read) -> io::Result<Request> {
    let mut raw = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    let end = loop {
        if let Some(at) = find(&raw, b"\r\n\r\n") {
            break at;
        }
        if raw.len() > MOST_HEAD {
            return Err(invalid("request head too large"));
        }
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            return Err(invalid("connection closed"));
        }
        raw.extend_from_slice(&chunk[..read]);
    };
    let head = std::str::from_utf8(&raw[..end]).map_err(|_| invalid("request head not UTF-8"))?;
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or("").split(' ');
    let method = first.next().unwrap_or("").to_owned();
    let target = first.next().unwrap_or("").to_owned();
    if method.is_empty() || !target.starts_with('/') {
        return Err(invalid("bad request line"));
    }
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(n, v)| (n.trim().to_owned(), v.trim().to_owned()))
        .collect();
    let mut request = Request {
        method,
        target,
        headers,
        body: raw[end + 4..].to_vec(),
    };
    if request
        .header("transfer-encoding")
        .is_some_and(|v| v.to_ascii_lowercase().contains("chunked"))
    {
        return Err(invalid("chunked request bodies are not supported"));
    }
    let length: usize = request
        .header("content-length")
        .map(|v| v.parse().map_err(|_| invalid("bad Content-Length")))
        .transpose()?
        .unwrap_or(0);
    if length > MOST_BODY {
        return Err(invalid("request body too large"));
    }
    while request.body.len() < length {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            return Err(invalid("connection closed"));
        }
        request.body.extend_from_slice(&chunk[..read]);
    }
    request.body.truncate(length);
    Ok(request)
}

fn invalid(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what)
}

pub(crate) fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Writes a whole answer and closes the exchange.
pub fn answer(
    stream: &mut impl Write,
    status: u16,
    kind: &str,
    extra: &[(&str, &str)],
    body: &[u8],
) -> io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {status} {}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\
         Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n",
        reason(status),
        body.len()
    );
    for (name, value) in extra {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

/// A JSON answer.
pub fn json(
    stream: &mut impl Write,
    status: u16,
    extra: &[(&str, &str)],
    value: &serde_json::Value,
) -> io::Result<()> {
    answer(
        stream,
        status,
        "application/json",
        extra,
        value.to_string().as_bytes(),
    )
}

/// An error in the shape OpenAI's clients read.
pub fn error(
    stream: &mut impl Write,
    status: u16,
    extra: &[(&str, &str)],
    message: &str,
) -> io::Result<()> {
    json(
        stream,
        status,
        extra,
        &serde_json::json!({ "error": { "message": message, "type": "haskone_share" } }),
    )
}

pub fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        204 => "No Content",
        302 => "Found",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        429 => "Too Many Requests",
        502 => "Bad Gateway",
        _ => "Status",
    }
}

#[cfg(test)]
mod tests {
    use super::{answer, read};

    #[test]
    fn reads_a_request_with_its_body() {
        let raw = b"POST /v1/chat/completions?x=1 HTTP/1.1\r\nHost: 192.0.2.10:31416\r\n\
                    Authorization: Bearer sk-test\r\nContent-Length: 5\r\n\r\nhelloEXTRA";
        let request = read(&mut &raw[..]).unwrap();
        assert_eq!(request.method, "POST");
        assert_eq!(request.path(), "/v1/chat/completions");
        assert_eq!(request.bearer(), Some("sk-test"));
        assert_eq!(request.header("host"), Some("192.0.2.10:31416"));
        assert_eq!(request.body, b"hello");
    }

    #[test]
    fn refuses_what_it_cannot_read() {
        assert!(read(&mut &b"GET / HTTP/1.1\r\nHost: x\r\n"[..]).is_err());
        assert!(read(&mut &b"GET nope HTTP/1.1\r\n\r\n"[..]).is_err());
        assert!(read(&mut &b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n"[..]).is_err());
        assert!(read(&mut &b"POST / HTTP/1.1\r\nContent-Length: 10\r\n\r\nshort"[..]).is_err());
    }

    #[test]
    fn writes_an_answer_that_closes() {
        let mut out = Vec::new();
        answer(&mut out, 404, "text/plain", &[("X-A", "b")], b"gone").unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("HTTP/1.1 404 Not Found\r\n"));
        assert!(text.contains("Content-Length: 4\r\n"));
        assert!(text.contains("Connection: close\r\n"));
        assert!(text.ends_with("\r\n\r\ngone"));
    }
}
