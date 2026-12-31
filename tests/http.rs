use infinite::http::{self, Route, Router};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    thread,
    time::Duration,
};

const SOURCE: &str = r#"
fn main() { print("must not run"); }
fn echo(query: string, body: string) -> string { return query + "|" + body; }
fn fault(query: string, body: string) -> string { let x=1/0; return "secret"; }
fn hidden(query: string, body: string) -> string { return "hidden"; }
fn wrong() -> int { return 42; }
"#;
const TOKEN: &str = "0123456789abcdefghijklmnopqrstuv";

fn request(method: &str, path: &str, host: &str, headers: &str, body: &str) -> String {
    format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\n{headers}\r\n{body}")
}

fn exchange(address: std::net::SocketAddr, data: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream.write_all(data.as_bytes()).unwrap();
    stream.shutdown(std::net::Shutdown::Write).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

#[test]
fn real_loopback_transport_and_security() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let host = address.to_string();
    let worker = thread::spawn(move || {
        let routes = [
            Route::new("GET", "/echo", "echo", "text").unwrap(),
            Route::new("POST", "/echo", "echo", "text").unwrap(),
            Route::new("GET", "/fault", "fault", "text").unwrap(),
        ];
        let router = Router::new(SOURCE, &routes, Some(TOKEN)).unwrap();
        http::serve(listener, &router, 9).unwrap();
    });
    let auth = format!("Authorization: Bearer {TOKEN}\r\n");
    let response = exchange(address, &request("GET", "/echo?q=hi", &host, &auth, ""));
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(response.ends_with("q=hi|"));
    assert!(response.contains("X-Content-Type-Options: nosniff"));
    assert!(response.contains("Content-Length: 5\r\n"));
    let post = format!("{auth}Content-Length: 5\r\n");
    let response = exchange(address, &request("POST", "/echo", &host, &post, "hello"));
    assert!(response.ends_with("|hello"));
    assert!(exchange(address, &request("GET", "/echo", &host, "", "")).starts_with("HTTP/1.1 401"));
    assert!(
        exchange(address, &request("GET", "/hidden", &host, &auth, "")).starts_with("HTTP/1.1 404")
    );
    assert!(
        exchange(address, &request("GET", "/fault", &host, &auth, ""))
            .ends_with("Internal Server Error")
    );
    assert!(
        exchange(address, &request("GET", "/echo", "evil.example", &auth, ""))
            .starts_with("HTTP/1.1 403")
    );
    assert!(exchange(
        address,
        &request(
            "GET",
            "/echo",
            &host,
            &format!("{auth}Origin: https://evil.example\r\n"),
            ""
        )
    )
    .starts_with("HTTP/1.1 403"));
    assert!(exchange(
        address,
        &request(
            "POST",
            "/echo",
            &host,
            &format!("{auth}Content-Length: 0\r\nTransfer-Encoding: chunked\r\n"),
            ""
        )
    )
    .starts_with("HTTP/1.1 400"));
    assert!(exchange(
        address,
        &request(
            "GET",
            "/echo",
            &host,
            &format!("{auth}Host: {host}\r\n"),
            ""
        )
    )
    .starts_with("HTTP/1.1 400"));
    worker.join().unwrap();
}

#[test]
fn route_permissions_and_signatures() {
    assert!(Route::new("GET", "/../secret", "echo", "text").is_err());
    assert!(Route::new("GET", "/%2e%2e", "echo", "text").is_err());
    assert!(Route::new("TRACE", "/", "echo", "text").is_err());
    assert!(Route::new("GET", "/", "echo", "text\r\nX-Bad: yes").is_err());
    let post = Route::new("POST", "/", "echo", "text").unwrap();
    assert!(Router::new(SOURCE, &[post], None).is_err());
    let wrong = Route::new("GET", "/", "wrong", "text").unwrap();
    assert!(Router::new(SOURCE, &[wrong], None).is_err());
    let get = Route::new("GET", "/", "echo", "text").unwrap();
    assert!(Router::new(SOURCE, &[get.clone(), get.clone()], None).is_err());
    assert!(Router::new(SOURCE, &[get], Some("short")).is_err());
}

#[test]
fn rejects_non_loopback_listeners() {
    let listener = TcpListener::bind("0.0.0.0:0").unwrap();
    let get = Route::new("GET", "/", "echo", "text").unwrap();
    let router = Router::new(SOURCE, &[get], None).unwrap();
    assert!(http::serve(listener, &router, 1).is_err());
}

#[test]
fn cli_refuses_invalid_route_before_binding() {
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_inf"))
        .args([
            "serve",
            "examples/backend/main.infy",
            "0",
            "--route",
            "POST",
            "/echo",
            "echo",
            "json",
        ])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("POST requires"));
}
