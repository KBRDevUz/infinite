use infinite::{
    ast::Type,
    native_ui::{Form, Kind},
    ui_config,
    ui_session::{Event, Session},
    ui_theme::{Color, Palette},
    value::Value,
};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

const SOURCE: &str = r#"
fn view(n:int)->string {
    if n==9 {return "invalid tree";}
    return "INFINITE-UI 1\ncard\nheading\tCounter\ncaption\tShared theme\ncallout\tNative Rust\ntext\t"+convert.int_string(n)+"\nbutton\tstep\naction\tadd\nend";
}
fn step(n:int,yes:bool)->int {if yes {return n+1;} return n;}
fn add(n:int,delta:int)->int {return n+delta;}
fn main(){}
"#;
const CONFIG: &str = "INFINITE-NATIVE 1\nstate\tint\t0\nview\tview\nevent\tstep\tstep\tbool\tIncrement\nevent\tadd\tadd\tint\tAdd amount\ntitle\tNative counter\ntheme\tdark\nchrome\tcustom\ntitle-height\t52\ntitle-bg\t#123456\ntitle-fg\t#ffffff\nminimize\tfalse\nmaximize-label\tMax\n";

#[test]
fn exact_shared_css_tokens_and_window_validation() {
    let light = Palette::load(false).unwrap();
    let dark = Palette::load(true).unwrap();
    assert_eq!(light.bg, Color(250, 250, 248));
    assert_eq!(dark.bg, Color(17, 18, 16));
    assert_eq!(light.radius, 8);
    let cfg = ui_config::parse(CONFIG).unwrap();
    assert_eq!(cfg.window.title_height, 52);
    assert_eq!(cfg.window.title_bg, Some(Color(18, 52, 86)));
    assert!(!cfg.window.minimize);
    assert_eq!(cfg.window.maximize_label, "Max");
    for invalid in [
        "width\t5",
        "title\tDuplicate",
        "unknown\t1",
        "event\tadd\tadd\tint\tAgain",
        "title-height\t2",
    ] {
        assert!(ui_config::parse(&format!("{CONFIG}{invalid}\n")).is_err());
    }
    let mut session = Session::with_layout(SOURCE, cfg.state, &cfg.view, cfg.events, true).unwrap();
    let form = Form::with_window(&session, &cfg.window, "").unwrap();
    assert!(form.controls.iter().any(|c| c.kind == Kind::Trigger(0)));
    assert!(form.controls.iter().any(|c| c.kind == Kind::Caption));
    assert!(form.controls.iter().any(|c| c.kind == Kind::Callout));
    session.dispatch("step", "true").unwrap();
    assert_eq!(session.state(), &Value::Int(1));
    assert!(session.dispatch("add", "8").is_err());
    assert_eq!(session.state(), &Value::Int(1));
    let wrong = Event {
        id: "step".into(),
        handler: "add".into(),
        input: Type::Int,
        label: "Wrong".into(),
    };
    assert!(infinite::ui_layout::parse("INFINITE-UI 1\nbutton\tstep", &[wrong]).is_err());
}

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "inf-native-ui-{}-{}",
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
fn real_rust_aot_ui_is_embedded_and_runs_without_source_or_browser() {
    let temp = Temp::new();
    let source = temp.0.join("app.infinite");
    let dest = temp.0.join("app.infapp");
    fs::write(&source, SOURCE).unwrap();
    fs::create_dir(temp.0.join("ui")).unwrap();
    fs::write(temp.0.join("ui/native.conf"), CONFIG).unwrap();
    let build = Command::new(env!("CARGO_BIN_EXE_inf"))
        .arg("build")
        .arg(&source)
        .arg("-o")
        .arg(&dest)
        .args(["--engine", "rust"])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(fs::read_to_string(dest.join("app.conf"))
        .unwrap()
        .contains("\nrust\nnative\n"));
    assert!(!dest.join("ui/index.html").exists());
    fs::remove_file(source).unwrap();
    fs::remove_dir_all(temp.0.join("ui")).unwrap();
    fs::remove_file(dest.join("source.infy")).unwrap();
    fs::remove_file(dest.join("ui/native.conf")).unwrap();
    let program = dest.join(if cfg!(windows) {
        "program.exe"
    } else {
        "program"
    });
    let run = |args: &[&str]| {
        Command::new(&program)
            .args(args)
            .env("RUSTC", "nonexistent")
            .output()
            .unwrap()
    };
    let result = run(&["--describe"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let text = String::from_utf8(result.stdout).unwrap();
    assert!(text.contains("Theme dark background #111210"));
    assert!(text.contains("Window Native counter (custom)"));
    let result = run(&["--event", "step", "true"]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8(result.stdout)
        .unwrap()
        .lines()
        .any(|line| line.starts_with("Label ") && line.ends_with(" 1")));
    assert!(!run(&["--event", "add", "9"]).status.success());
    assert!(!run(&["--event", "unknown", "true"]).status.success());
    let no_open = Command::new(env!("CARGO_BIN_EXE_inf"))
        .arg("app-run")
        .arg(&dest)
        .arg("--no-open")
        .output()
        .unwrap();
    assert!(no_open.status.success());
    #[cfg(windows)]
    {
        let smoke = run(&["--smoke"]);
        assert!(
            smoke.status.success(),
            "{}",
            String::from_utf8_lossy(&smoke.stderr)
        );
    }
}

#[test]
fn bad_gui_signature_fails_before_output() {
    let module = infinite::ir::compile(SOURCE).unwrap();
    assert!(infinite::native::emit_ui(
        &module,
        &CONFIG.replace("step\tstep\tbool", "step\tstep\tint")
    )
    .is_err());
    assert!(
        infinite::native::emit_ui(&module, &CONFIG.replace("view\tview", "view\tmain")).is_err()
    );
}
