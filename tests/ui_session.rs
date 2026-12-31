use infinite::{
    ast::Type,
    http,
    ui_session::{Event, Session},
    value::Value,
};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
};

const SOURCE: &str = r#"
fn view(state: int) -> string {
    if state == 9 { throw { "view fails" }; }
    return convert.int_string(state);
}
fn add(state: int, amount: int) -> int { return state + amount; }
fn reveal(state: int, amount: int) -> int { return 999; }
fn main() {}
"#;

fn session() -> Session {
    Session::new(
        SOURCE,
        Value::Int(0),
        "view",
        vec![Event {
            id: "increment".into(),
            handler: "add".into(),
            input: Type::Int,
            label: "Add <amount>".into(),
        }],
    )
    .unwrap()
}

#[test]
fn typed_state_rolls_back_failed_handlers_and_views() {
    let mut ui = session();
    assert_eq!(ui.text(), "0");
    assert_eq!(ui.dispatch("increment", "4").unwrap(), "4");
    assert!(ui.dispatch("increment", "5").is_err());
    assert!(ui.dispatch("increment", "9223372036854775807").is_err());
    assert!(ui.dispatch("increment", "1.5").is_err());
    assert!(ui.dispatch("reveal", "1").is_err());
    assert_eq!(ui.state(), &Value::Int(4));
    assert_eq!(ui.text(), "4");
    assert!(ui.page().contains("Add &lt;amount&gt;"));
}

#[test]
fn duplicate_events_and_bad_signatures_rejected() {
    let event = Event {
        id: "add".into(),
        handler: "add".into(),
        input: Type::Bool,
        label: "Add".into(),
    };
    assert!(Session::new(SOURCE, Value::Int(0), "view", vec![event.clone()]).is_err());
    assert!(Session::new(SOURCE, Value::Int(0), "view", vec![event.clone(), event]).is_err());
}

fn request(address: std::net::SocketAddr, line: &str, headers: &str, body: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    let request = format!(
        "{line} HTTP/1.1\r\nHost: {address}\r\n{headers}Content-Length: {}\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes()).unwrap();
    stream.shutdown(std::net::Shutdown::Write).unwrap();
    let mut text = String::new();
    stream.read_to_string(&mut text).unwrap();
    text
}

#[test]
fn real_loopback_ui_serves_assets_and_authenticates_state_events() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let token = "abcdefghijklmnopqrstuvwxyz0123456789";
    let worker = std::thread::spawn(move || {
        http::serve_ui(listener, &mut session(), token, 8).unwrap();
    });
    let auth = format!("Authorization: Bearer {token}\r\n");
    let page = request(address, "GET /", "", "");
    assert!(page.starts_with("HTTP/1.1 200"));
    assert!(page.contains("script-src 'self'"));
    assert!(page.contains("aria-live"));
    assert!(request(address, "GET /app.js", "", "").contains("textContent"));
    let style = request(address, "GET /app.css", "", "");
    let (headers, stylesheet) = style.split_once("\r\n\r\n").unwrap();
    assert!(headers.contains("text/css"));
    assert!(stylesheet.starts_with(include_str!("../uilibs/infinite.css")));
    assert!(stylesheet.contains(".inf-card"));
    assert!(stylesheet.contains("--ui-bg: #111210"));
    assert!(request(address, "GET /state", "", "").starts_with("HTTP/1.1 401"));
    assert!(request(address, "POST /event/increment", "", "4").starts_with("HTTP/1.1 401"));
    assert!(request(address, "POST /event/increment", &auth, "4").ends_with("\r\n\r\n4"));
    let cross = format!("{auth}Origin: https://attacker.invalid\r\n");
    assert!(request(address, "POST /event/increment", &cross, "2").starts_with("HTTP/1.1 403"));
    assert!(request(address, "GET /state", &auth, "").ends_with("\r\n\r\n4"));
    worker.join().unwrap();
}

const TREE: &str = r#"
fn view(state: int) -> string {
    if state == 9 { return "INFINITE-UI 1\nrow"; }
    return "INFINITE-UI 1\ncard\nheading\tCounter\ntext\t" + convert.int_string(state) + "\naction\tincrement\nend";
}
fn add(state: int, amount: int) -> int { return state + amount; }
fn main() {}
"#;

fn tree_session() -> Session {
    Session::with_layout(
        TREE,
        Value::Int(0),
        "view",
        vec![Event {
            id: "increment".into(),
            handler: "add".into(),
            input: Type::Int,
            label: "Add".into(),
        }],
        true,
    )
    .unwrap()
}

#[test]
fn tree_components_are_bounded_and_transactional() {
    let mut ui = tree_session();
    assert!(ui.text().contains("\"kind\":\"card\""));
    assert!(ui.text().contains("\"input\":\"increment:int\""));
    assert!(ui
        .dispatch("increment", "4")
        .unwrap()
        .contains("\"text\":\"4\""));
    assert!(ui.dispatch("increment", "5").is_err());
    assert_eq!(ui.state(), &Value::Int(4));
    assert!(ui.text().contains("\"text\":\"4\""));
    for invalid in [
        "INFINITE-UI 1\nend",
        "INFINITE-UI 1\nprogress\t101",
        "INFINITE-UI 1\naction\treveal",
        "INFINITE-UI 1\nhtml\t<script>",
    ] {
        assert!(infinite::ui_layout::render(invalid, ui.events()).is_err());
    }
    let text =
        infinite::ui_layout::render("INFINITE-UI 1\ntext\t<script>\\\"", ui.events()).unwrap();
    assert!(text.contains("<script>"));
    assert!(text.contains(r#"\\\""#));
    assert!(infinite::ui_layout::render(
        &format!("INFINITE-UI 1\n{}", "row\n".repeat(10)),
        ui.events()
    )
    .is_err());
}

#[test]
fn real_tree_and_trusted_assets_use_fixed_authenticated_routes() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let token = "abcdefghijklmnopqrstuvwxyz0123456789";
    let worker = std::thread::spawn(move || {
        http::serve_ui_assets(
            listener,
            &mut tree_session(),
            token,
            7,
            &http::UiAssets {
                html: Some("<!doctype html><title>Trusted local UI</title>".into()),
                style: Some(".trusted {color:red}".into()),
                script: Some("document.title = 'trusted';".into()),
            },
        )
        .unwrap();
    });
    let auth = format!("Authorization: Bearer {token}\r\n");
    assert!(request(address, "GET /", "", "").contains("Trusted local UI"));
    assert!(request(address, "GET /app.css", "", "").contains(".trusted"));
    assert!(request(address, "GET /custom.js", "", "").contains("document.title"));
    assert!(request(address, "GET /state", "", "").starts_with("HTTP/1.1 401"));
    let state = request(address, "GET /state", &auth, "");
    assert!(state.contains("application/json; charset=utf-8"));
    assert!(state.contains("\"kind\":\"card\""));
    assert!(request(address, "POST /event/increment", &auth, "7").contains("\"text\":\"7\""));
    assert!(request(address, "GET /Cargo.toml", &auth, "").starts_with("HTTP/1.1 404"));
    worker.join().unwrap();
}
