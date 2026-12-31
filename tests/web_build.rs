use infinite::web_build;
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "inf-web-build-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn build_inf_css_and_external_html_js() {
    let dir = Temp::new();
    let entry = dir.0.join("ui.infy");
    let style = dir.0.join("style.css");
    let script = dir.0.join("logic.js");
    let output = dir.0.join("dist");
    fs::write(
        &entry,
        r#"fn main(){print(ui.document("Demo",ui.element("h1","Hello","title"),true));}"#,
    )
    .unwrap();
    fs::write(&style, ".title { color: red; }").unwrap();
    fs::write(&script, "document.title = 'Ready';").unwrap();
    web_build::build(&entry, &style, Some(&script), None, &output).unwrap();
    assert!(fs::read_to_string(output.join("index.html"))
        .unwrap()
        .contains("<h1 class=\"title\">Hello</h1>"));
    assert_eq!(
        fs::read_to_string(output.join("app.css")).unwrap(),
        ".title { color: red; }"
    );
    assert_eq!(
        fs::read(output.join("app.js")).unwrap(),
        fs::read(&script).unwrap()
    );
    assert!(web_build::build(&entry, &style, None, None, &output).is_err());
    let alternate = dir.0.join("ui.infinite");
    let legacy = dir.0.join("ui.inf");
    fs::copy(&entry, &alternate).unwrap();
    fs::copy(&entry, &legacy).unwrap();
    let alias_output = dir.0.join("alias");
    web_build::build(&alternate, &style, Some(&script), None, &alias_output).unwrap();
    assert_eq!(
        fs::read(alias_output.join("index.html")).unwrap(),
        fs::read(output.join("index.html")).unwrap()
    );
    let rejected = dir.0.join("legacy");
    assert!(web_build::build(&legacy, &style, None, None, &rejected).is_err());
    assert!(!rejected.exists());
    let html = dir.0.join("external.html");
    fs::write(
        &html,
        "<!doctype html><html><head></head><body><p>External</p></body></html>",
    )
    .unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_inf"))
        .arg("web-build")
        .arg(&html)
        .arg(&style)
        .arg("-o")
        .arg(dir.0.join("external"))
        .output()
        .unwrap();
    assert!(result.status.success(), "{:?}", result);
    assert_eq!(
        fs::read(dir.0.join("external/index.html")).unwrap(),
        fs::read(html).unwrap()
    );
}

#[test]
fn reject_oversize_bad_document_and_missing_sass() {
    let dir = Temp::new();
    let entry = dir.0.join("app.infy");
    let style = dir.0.join("style.scss");
    let output = dir.0.join("dist");
    fs::write(&entry, "fn main(){print(42);}").unwrap();
    fs::write(&style, "a { color: red; }").unwrap();
    assert!(web_build::build(&entry, &style, None, None, &output).is_err());
    assert!(!output.exists());
    fs::write(&entry, r#"fn main(){print(ui.document("X","",false));}"#).unwrap();
    assert!(web_build::build(&entry, &style, None, None, &output)
        .unwrap_err()
        .contains("--sass"));
    assert!(!output.exists());
    fs::write(&entry, vec![b'a'; 1_048_577]).unwrap();
    assert!(web_build::read_bounded(&entry).is_err());
    let command = Command::new(env!("CARGO_BIN_EXE_inf"))
        .arg("run")
        .arg(entry)
        .output()
        .unwrap();
    assert!(!command.status.success());
    assert!(String::from_utf8_lossy(&command.stderr).contains("file size limit"));
}
