//! Local development HTTP/1.1 adapter for trusted INFINITE applications.
//! One request per connection. No public listener, proxy, TLS or sandbox.
use crate::{ast::Type, backend::Backend, value::Value};
use std::{
    collections::{HashMap, HashSet},
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    time::{Duration, Instant},
};

const MAX_HEAD: usize = 16_384;
const MAX_BODY: usize = 65_536;
const MAX_RESPONSE: usize = 1_048_576;
const IO_LIMIT: Duration = Duration::from_secs(3);

#[derive(Clone)]
pub struct Route {
    method: String,
    path: String,
    handler: String,
    mime: &'static str,
}

fn valid_path(path: &str) -> bool {
    path == "/"
        || (path.starts_with('/')
            && path.len() <= 1024
            && path[1..].split('/').all(|part| {
                !part.is_empty()
                    && part != "."
                    && part != ".."
                    && part.bytes().all(|b| {
                        b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~')
                    })
            }))
}

impl Route {
    pub fn new(method: &str, path: &str, handler: &str, kind: &str) -> Result<Self, String> {
        let mime = match kind {
            "text" => "text/plain; charset=utf-8",
            "html" => "text/html; charset=utf-8",
            "json" => "application/json; charset=utf-8",
            _ => return Err("route format must be text, html or json".into()),
        };
        if !matches!(method, "GET" | "POST")
            || !valid_path(path)
            || handler.is_empty()
            || handler.len() > 128
            || !handler
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err("invalid local HTTP route".into());
        }
        Ok(Self {
            method: method.into(),
            path: path.into(),
            handler: handler.into(),
            mime,
        })
    }
}

pub struct Router {
    backend: Backend,
    routes: Vec<Route>,
    token: Option<String>,
}

impl Router {
    /// If a bearer token is supplied, every route requires it. POST routes
    /// require a token; token values are never passed to INFINITE handlers.
    pub fn new(source: &str, routes: &[Route], token: Option<&str>) -> Result<Self, String> {
        if routes.is_empty() || routes.len() > 128 {
            return Err("invalid HTTP route count".into());
        }
        if token.is_some_and(|t| {
            !(32..=128).contains(&t.len())
                || !t
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        }) || (token.is_none() && routes.iter().any(|r| r.method == "POST"))
        {
            return Err("POST requires an explicit 32..128 character bearer token".into());
        }
        let mut keys = HashSet::new();
        let mut exports = HashSet::new();
        for route in routes {
            if !keys.insert((route.method.as_str(), route.path.as_str())) {
                return Err("duplicate HTTP route".into());
            }
            exports.insert(route.handler.as_str());
        }
        let exports: Vec<_> = exports.into_iter().collect();
        let backend = Backend::compile(source, &exports).map_err(|e| e.to_string())?;
        for handler in exports {
            if backend.signature(handler) != Some((&[Type::String, Type::String][..], Type::String))
            {
                return Err("HTTP handler must be fn(query:string,body:string)->string".into());
            }
        }
        Ok(Self {
            backend,
            routes: routes.to_vec(),
            token: token.map(str::to_owned),
        })
    }

    fn dispatch(&self, request: Request) -> Response {
        if let Some(token) = &self.token {
            let supplied = request.auth.strip_prefix("Bearer ").unwrap_or("");
            if !same_token(token.as_bytes(), supplied.as_bytes()) {
                return Response::error(401);
            }
        }
        let Some(route) = self
            .routes
            .iter()
            .find(|r| r.method == request.method && r.path == request.path)
        else {
            if self.routes.iter().any(|r| r.path == request.path) {
                return Response::error(405);
            }
            return Response::error(404);
        };
        match self.backend.invoke(
            &route.handler,
            vec![
                Value::String(request.query.into()),
                Value::String(request.body.into()),
            ],
        ) {
            Ok(result) => match result.value {
                Value::String(text) if text.len() <= MAX_RESPONSE => Response {
                    status: 200,
                    mime: route.mime,
                    body: text.to_string(),
                },
                _ => Response::error(500),
            },
            Err(_) => Response::error(500),
        }
    }
}

// The comparison does not return early on different bytes. Length is public;
// this is a local development bearer check, not a cryptographic protocol.
fn same_token(expected: &[u8], actual: &[u8]) -> bool {
    if expected.len() != actual.len() {
        return false;
    }
    expected
        .iter()
        .zip(actual)
        .fold(0u8, |diff, (a, b)| diff | (a ^ b))
        == 0
}

struct Head {
    method: String,
    path: String,
    query: String,
    auth: String,
    length: usize,
}
struct Request {
    method: String,
    path: String,
    query: String,
    auth: String,
    body: String,
}

fn parse_head(bytes: &[u8], address: SocketAddr) -> Result<Head, u16> {
    if bytes.len() > MAX_HEAD {
        return Err(431);
    }
    let head = std::str::from_utf8(bytes).map_err(|_| 400u16)?;
    let mut lines = head.split("\r\n");
    let line = lines.next().ok_or(400u16)?;
    let parts: Vec<_> = line.split(' ').collect();
    let [method, target, "HTTP/1.1"] = parts.as_slice() else {
        return Err(400);
    };
    if !matches!(*method, "GET" | "POST") {
        return Err(405);
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    if !valid_path(path)
        || query.len() > 4096
        || !query
            .bytes()
            .all(|b| (0x21..=0x7e).contains(&b) && b != b'#')
    {
        return Err(400);
    }
    let mut headers = HashMap::new();
    for line in lines {
        if headers.len() >= 64 {
            return Err(431);
        }
        let (key, value) = line.split_once(':').ok_or(400u16)?;
        if key.is_empty()
            || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || !value.bytes().all(|b| (0x20..=0x7e).contains(&b))
            || headers
                .insert(key.to_ascii_lowercase(), value.trim_matches(' '))
                .is_some()
        {
            return Err(400);
        }
    }
    for forbidden in ["transfer-encoding", "upgrade", "expect", "proxy-connection"] {
        if headers.contains_key(forbidden) {
            return Err(400);
        }
    }
    let host = address.to_string();
    if headers.get("host").copied() != Some(host.as_str()) {
        return Err(403);
    }
    let origin = format!("http://{host}");
    if headers.get("origin").is_some_and(|v| *v != origin.as_str())
        || headers
            .get("sec-fetch-site")
            .is_some_and(|v| !matches!(*v, "same-origin" | "none"))
    {
        return Err(403);
    }
    let length = match headers.get("content-length") {
        Some(value) if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) => {
            value.parse::<usize>().map_err(|_| 413u16)?
        }
        Some(_) => return Err(400),
        None if *method == "POST" => return Err(411),
        None => 0,
    };
    if length > MAX_BODY {
        return Err(413);
    }
    if *method == "GET" && length != 0 {
        return Err(400);
    }
    Ok(Head {
        method: (*method).into(),
        path: path.into(),
        query: query.into(),
        auth: headers.get("authorization").copied().unwrap_or("").into(),
        length,
    })
}

fn read_timed(stream: &mut TcpStream, bytes: &mut [u8], deadline: Instant) -> Result<usize, u16> {
    let remaining = deadline
        .checked_duration_since(Instant::now())
        .ok_or(408u16)?;
    if remaining.is_zero() {
        return Err(408);
    }
    stream
        .set_read_timeout(Some(remaining))
        .map_err(|_| 400u16)?;
    stream.read(bytes).map_err(|error| {
        if matches!(
            error.kind(),
            std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
        ) {
            408
        } else {
            400
        }
    })
}

fn read_request(stream: &mut TcpStream, address: SocketAddr) -> Result<Request, u16> {
    let deadline = Instant::now() + IO_LIMIT;
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 4096];
    let header_end = loop {
        if let Some(i) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
            if i + 4 > MAX_HEAD {
                return Err(431);
            }
            break i;
        }
        if buffer.len() >= MAX_HEAD {
            return Err(431);
        }
        let n = read_timed(stream, &mut chunk, deadline)?;
        if n == 0 {
            return Err(400);
        }
        buffer.extend_from_slice(&chunk[..n]);
    };
    let head = parse_head(&buffer[..header_end], address)?;
    let body_start = header_end + 4;
    let expected = body_start + head.length;
    if buffer.len() > expected {
        return Err(400);
    }
    while buffer.len() < expected {
        let count = chunk.len().min(expected - buffer.len());
        let n = read_timed(stream, &mut chunk[..count], deadline)?;
        if n == 0 {
            return Err(400);
        }
        buffer.extend_from_slice(&chunk[..n]);
    }
    let body = std::str::from_utf8(&buffer[body_start..]).map_err(|_| 400u16)?;
    Ok(Request {
        method: head.method,
        path: head.path,
        query: head.query,
        auth: head.auth,
        body: body.into(),
    })
}

struct Response {
    status: u16,
    mime: &'static str,
    body: String,
}
fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        411 => "Length Required",
        413 => "Payload Too Large",
        431 => "Request Header Fields Too Large",
        _ => "Internal Server Error",
    }
}
impl Response {
    fn error(status: u16) -> Self {
        Self {
            status,
            mime: "text/plain; charset=utf-8",
            body: reason(status).into(),
        }
    }
    fn write(&self, stream: &mut TcpStream) -> std::io::Result<()> {
        self.write_policy(stream, false)
    }

    fn write_policy(&self, stream: &mut TcpStream, ui: bool) -> std::io::Result<()> {
        stream.set_write_timeout(Some(IO_LIMIT))?;
        let auth = if self.status == 401 {
            "WWW-Authenticate: Bearer\r\n"
        } else {
            ""
        };
        let allow = if self.status == 405 {
            "Allow: GET, POST\r\n"
        } else {
            ""
        };
        let policy = if ui {
            "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'"
        } else {
            "default-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'"
        };
        write!(stream, "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: {policy}\r\n{auth}{allow}\r\n", self.status, reason(self.status), self.mime, self.body.len())?;
        stream.write_all(self.body.as_bytes())
    }
}

/// Private installer control transport. Only fixed public presentation assets
/// are served without a per-launch capability; every state read and action
/// requires the bearer. The existing strict HTTP parser enforces loopback Host,
/// origin, request limits, deadlines and no transfer encoding.
pub fn serve_installer_control(
    listener: TcpListener,
    token: &str,
    mut dispatch: impl FnMut(&str, &str, &str) -> (u16, &'static str, String, bool),
    active: impl Fn() -> bool,
) -> Result<(), String> {
    let address = listener.local_addr().map_err(|e| e.to_string())?;
    if address.ip() != std::net::IpAddr::V4(Ipv4Addr::LOCALHOST)
        || token.len() != 64
        || !token.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err("Invalid installer control endpoint".into());
    }
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let mut last = Instant::now();
    loop {
        let (mut stream, peer) = match listener.accept() {
            Ok(pair) => pair,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if !active() && last.elapsed() >= Duration::from_secs(900) {
                    return Ok(());
                }
                std::thread::sleep(Duration::from_millis(30));
                continue;
            }
            Err(e) => return Err(e.to_string()),
        };
        if !peer.ip().is_loopback() {
            continue;
        }
        // Accepted sockets must use blocking I/O for the bounded HTTP reader.
        stream.set_nonblocking(false).map_err(|e| e.to_string())?;
        let mut stop = false;
        let response = match read_request(&mut stream, address) {
            Ok(request) => {
                let public = request.method == "GET"
                    && matches!(
                        request.path.as_str(),
                        "/" | "/infinite.css"
                            | "/setup.css"
                            | "/setup.js"
                            | "/controls.js"
                            | "/brand/vscode.svg"
                            | "/brand/cursor.svg"
                            | "/brand/vscodium.svg"
                            | "/brand/sublimetext.svg"
                            | "/brand/vim.svg"
                            | "/brand/neovim.svg"
                            | "/brand/emacs.svg"
                            | "/brand/notepadplusplus.svg"
                            | "/brand/licenses"
                    );
                let authorized = request
                    .auth
                    .strip_prefix("Bearer ")
                    .is_some_and(|supplied| same_token(token.as_bytes(), supplied.as_bytes()));
                if !public && !authorized {
                    Response::error(401)
                } else if !request.query.is_empty() {
                    Response::error(400)
                } else {
                    if authorized {
                        last = Instant::now();
                    }
                    let (status, mime, body, finish) =
                        dispatch(&request.method, &request.path, &request.body);
                    stop = finish;
                    Response { status, mime, body }
                }
            }
            Err(status) => Response::error(status),
        };
        let _ = response.write_policy(&mut stream, true);
        if stop && !active() {
            return Ok(());
        }
    }
}

/// Sequential loopback-only development server; one request per connection.
/// Stop after the explicit connection count. No worker queue or public bind.
pub fn serve(listener: TcpListener, router: &Router, max_connections: usize) -> Result<(), String> {
    let address = listener.local_addr().map_err(|e| e.to_string())?;
    if address.ip() != std::net::IpAddr::V4(Ipv4Addr::LOCALHOST)
        || !(1..=1_000_000).contains(&max_connections)
    {
        return Err(
            "HTTP development server requires 127.0.0.1 and bounded connection count".into(),
        );
    }
    for _ in 0..max_connections {
        let (mut stream, peer) = listener.accept().map_err(|e| e.to_string())?;
        if !peer.ip().is_loopback() {
            continue;
        }
        let response = match read_request(&mut stream, address) {
            Ok(request) => router.dispatch(request),
            Err(status) => Response::error(status),
        };
        // A client can disconnect; keep the listener alive.
        let _ = response.write(&mut stream);
    }
    Ok(())
}

/// Serve only fixed UI assets and explicitly declared typed events. State
/// reads and mutations require a bearer token. The existing HTTP parser
/// enforces loopback Host/origin/framing and input bounds.
pub fn serve_ui(
    listener: TcpListener,
    session: &mut crate::ui_session::Session,
    token: &str,
    max_connections: usize,
) -> Result<(), String> {
    serve_ui_assets(
        listener,
        session,
        token,
        max_connections,
        &UiAssets::default(),
    )
}

#[derive(Default)]
pub struct UiAssets {
    pub html: Option<String>,
    pub style: Option<String>,
    pub script: Option<String>,
}

/// Custom assets are explicit trusted local files, snapshotted by the caller.
/// The server never resolves arbitrary request paths to the filesystem.
pub fn serve_ui_assets(
    listener: TcpListener,
    session: &mut crate::ui_session::Session,
    token: &str,
    max_connections: usize,
    assets: &UiAssets,
) -> Result<(), String> {
    if !(32..=128).contains(&token.len())
        || !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err("UI requires an explicit 32..128 character bearer token".into());
    }
    let address = listener.local_addr().map_err(|e| e.to_string())?;
    if address.ip() != std::net::IpAddr::V4(Ipv4Addr::LOCALHOST)
        || !(1..=1_000_000).contains(&max_connections)
    {
        return Err("UI requires 127.0.0.1 and bounded connection count".into());
    }
    if [&assets.html, &assets.style, &assets.script]
        .into_iter()
        .flatten()
        .any(|asset| asset.len() > 1_048_576)
        || assets.html.as_ref().is_some_and(|html| {
            !html
                .trim_start()
                .to_ascii_lowercase()
                .starts_with("<!doctype html>")
        })
    {
        return Err("invalid or oversized trusted UI assets".into());
    }
    let mut page = assets.html.clone().unwrap_or_else(|| session.page());
    if assets.html.is_none() && assets.script.is_some() {
        page = page.replace(
            "</head>",
            "<script src=\"/custom.js\" defer></script></head>",
        );
    }
    let style = format!(
        "{}\n{}",
        crate::ui_session::CSS,
        assets.style.as_deref().unwrap_or("")
    );
    for _ in 0..max_connections {
        let (mut stream, peer) = listener.accept().map_err(|e| e.to_string())?;
        if !peer.ip().is_loopback() {
            continue;
        }
        let response = match read_request(&mut stream, address) {
            Ok(request) => ui_dispatch(
                session,
                token,
                &page,
                &style,
                assets.script.as_deref(),
                request,
            ),
            Err(status) => Response::error(status),
        };
        let _ = response.write_policy(&mut stream, true);
        // A rejected header may leave request bytes unread. Close the write
        // side gracefully and drain a strictly bounded amount before dropping
        // the socket, so the client can read its error status without a reset.
        if response.status >= 400 {
            let _ = stream.shutdown(std::net::Shutdown::Write);
            let deadline = Instant::now() + Duration::from_millis(100);
            let mut remaining = MAX_HEAD + MAX_BODY;
            let mut scratch = [0u8; 4096];
            while remaining > 0 {
                let capacity = scratch.len().min(remaining);
                match read_timed(&mut stream, &mut scratch[..capacity], deadline) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => remaining -= n,
                }
            }
        }
    }
    Ok(())
}

fn ui_dispatch(
    session: &mut crate::ui_session::Session,
    token: &str,
    page: &str,
    style: &str,
    script: Option<&str>,
    request: Request,
) -> Response {
    let text = |mime, body: &str| Response {
        status: 200,
        mime,
        body: body.to_owned(),
    };
    if !request.query.is_empty() {
        return Response::error(400);
    }
    if request.method == "GET" {
        match request.path.as_str() {
            "/" => return text("text/html; charset=utf-8", page),
            "/app.js" => return text("text/javascript; charset=utf-8", crate::ui_session::JS),
            "/app.css" => return text("text/css; charset=utf-8", style),
            "/custom.js" if script.is_some() => {
                return text("text/javascript; charset=utf-8", script.unwrap_or(""))
            }
            _ => {}
        }
    }
    let supplied = request.auth.strip_prefix("Bearer ").unwrap_or("");
    if !same_token(token.as_bytes(), supplied.as_bytes()) {
        return Response::error(401);
    }
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/state") => text(session.content_type(), session.text()),
        ("POST", path) if path.starts_with("/event/") => {
            let event = &path[7..];
            if !session.events().iter().any(|e| e.id == event) {
                return Response::error(404);
            }
            let mime = session.content_type();
            match session.dispatch(event, &request.body) {
                Ok(value) => text(mime, value),
                Err(_) => Response::error(400),
            }
        }
        _ => Response::error(404),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parser_rejects_ambiguous_and_overlarge_requests() {
        let address: SocketAddr = "127.0.0.1:9000".parse().unwrap();
        for (head, status) in [
            ("POST / HTTP/1.1\r\nHost: 127.0.0.1:9000", 411),
            (
                "POST / HTTP/1.1\r\nHost: 127.0.0.1:9000\r\nContent-Length: 65537",
                413,
            ),
            (
                "POST / HTTP/1.1\r\nHost: 127.0.0.1:9000\r\nContent-Length: +3",
                400,
            ),
            (
                "GET / HTTP/1.1\r\nHost: 127.0.0.1:9000\r\nContent-Length: 1",
                400,
            ),
            ("GET /%2e HTTP/1.1\r\nHost: 127.0.0.1:9000", 400),
            ("GET / HTTP/1.1\r\nHost: 127.0.0.1:9000\r\n host: x", 400),
            (
                "GET / HTTP/1.1\r\nHost: 127.0.0.1:9000\r\nSec-Fetch-Site: cross-site",
                403,
            ),
        ] {
            assert_eq!(parse_head(head.as_bytes(), address).err(), Some(status));
        }
    }
}
