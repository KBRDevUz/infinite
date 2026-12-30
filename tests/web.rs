use infinite::{run, run_ir, run_optimized, web};

#[test]
fn context_specific_escaping() {
    assert_eq!(
        web::escape_html("<script>&\"'").unwrap(),
        "&lt;script&gt;&amp;&quot;&#39;"
    );
    assert_eq!(
        web::json_quote("a\n\u{0000}\"\\").unwrap(),
        "\"a\\n\\u0000\\\"\\\\\""
    );
    assert_eq!(
        web::url_encode("a b/世界").unwrap(),
        "a%20b%2F%E4%B8%96%E7%95%8C"
    );
}

#[test]
fn safe_elements_and_assets() {
    let result = web::element("p", "<script>alert(1)</script>", "notice").unwrap();
    assert_eq!(
        result,
        "<p class=\"notice\">&lt;script&gt;alert(1)&lt;/script&gt;</p>"
    );
    for tag in ["script", "iframe", "svg", "img", "p onclick=x"] {
        assert!(web::element(tag, "x", "").is_err());
    }
    assert!(web::element("p", "x", "x\" onclick=\"a").is_err());
    let document = web::document("Hello <world>", &result, false).unwrap();
    assert!(document.contains("script-src 'none'"));
    assert!(document.contains("<title>Hello &lt;world&gt;</title>"));
    assert!(document.contains("href=\"app.css\""));
    assert!(!document.contains("src=\"app.js\""));
    assert!(web::document("App", "", true)
        .unwrap()
        .contains("src=\"app.js\""));
}

#[test]
fn language_web_builtins_conform() {
    let source = r#"fn main(){
        let text = ui.element("p","<hello>&","content");
        print(ui.document("App", ui.group("main",text,"panel"),false));
        print(web.json_quote("hello\n"));
        print(web.url_encode("a b"));
        print(web.html_escape("<x>"));
    }"#;
    let expected = run(source).unwrap();
    assert_eq!(expected, run_ir(source).unwrap());
    assert_eq!(expected, run_optimized(source).unwrap());
}

#[test]
fn oversized_input_rejected() {
    assert!(web::escape_html(&"<".repeat(300000)).is_err());
    assert!(web::json_quote(&"\u{0000}".repeat(180000)).is_err());
    assert!(web::document("title", &"a".repeat(1_048_576), false).is_err());
}
