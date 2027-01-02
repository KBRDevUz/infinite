use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "inf-app-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_inf"))
        .env("RUSTC", "nonexistent-infinite-rustc")
        .args(args)
        .output()
        .unwrap()
}
fn ok(result: Output) -> String {
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}
#[test]
fn auto_vm_build_runs_without_rust_and_renders_escaped_monochrome_output() {
    let tmp = Temp::new();
    let input = tmp.0.join("main.infinite");
    let output = tmp.0.join("app.infapp");
    fs::write(&input, "fn main() { print(\"<hello>&\"); }").unwrap();
    let source = input.to_str().unwrap();
    let app = output.to_str().unwrap();
    assert!(ok(cli(&["build", source, "-o", app])).contains("infinite"));
    fs::remove_file(&input).unwrap();
    let runtime = output.join(if cfg!(windows) {
        "runtime/inf.exe"
    } else {
        "runtime/inf"
    });
    let result = Command::new(runtime)
        .args(["app-run", app, "--no-open"])
        .output()
        .unwrap();
    assert_eq!(ok(result), "<hello>&\n");
    assert!(fs::read_to_string(output.join("ui/infinite-result.html"))
        .unwrap()
        .contains("&lt;hello&gt;&amp;"));
    assert!(fs::read_to_string(output.join("ui/index.html"))
        .unwrap()
        .contains("infinite-result.html"));
    assert!(output
        .join(if cfg!(windows) { "run.cmd" } else { "run.sh" })
        .is_file());
    assert!(!cli(&["build", source, "-o", app]).status.success());
}
#[test]
fn project_bundle_retains_locked_dependencies_and_existing_ui() {
    let tmp = Temp::new();
    let input = tmp.0.join("app");
    let output = tmp.0.join("app.infapp");
    let root = input.to_str().unwrap();
    let app = output.to_str().unwrap();
    ok(cli(&["new", root]));
    ok(cli(&["pkg", "builtin", root, "geomx"]));
    fs::write(
        input.join("src/main.infy"),
        "fn main(){ print(geomx.rectangle_area(2.0,3.0)); }",
    )
    .unwrap();
    fs::create_dir(input.join("ui")).unwrap();
    fs::write(input.join("ui/index.html"), "<h1>Custom UI</h1>").unwrap();
    fs::write(input.join("ui/app.css"), "body { color: black; }").unwrap();
    fs::write(input.join(".env"), "PRIVATE=never-copy").unwrap();
    ok(cli(&["build", root, "-o", app, "--engine", "infinite"]));
    fs::remove_dir_all(input).unwrap();
    assert_eq!(ok(cli(&["app-run", app, "--no-open"])), "6\n");
    assert_eq!(
        fs::read_to_string(output.join("ui/index.html")).unwrap(),
        "<h1>Custom UI</h1>"
    );
    assert!(!output.join("project/.env").exists());
    assert!(output.join("project/inf.lock").is_file());
}
#[test]
fn rejects_games_large_projects_and_over_budget_assets() {
    let tmp = Temp::new();
    let root = tmp.0.join("app");
    let out = tmp.0.join("app.infapp");
    let root_str = root.to_str().unwrap();
    let dest = out.to_str().unwrap();
    ok(cli(&["new", root_str]));
    for kind in ["game", "large"] {
        let result = cli(&["build", root_str, "-o", dest, "--kind", kind]);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("Rust"));
        assert!(!out.exists());
    }
    fs::create_dir(root.join("ui")).unwrap();
    fs::write(root.join("ui/index.html"), "<h1>App</h1>").unwrap();
    fs::write(root.join("ui/over.js"), vec![b'x'; 16_000_001]).unwrap();
    let result = cli(&["build", root_str, "-o", dest, "--engine", "auto"]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("16 MB"));
    assert!(!out.exists());
}

#[test]
fn explicit_rust_application_builds_and_runs_native_program() {
    let tmp = Temp::new();
    let input = tmp.0.join("main.infy");
    let output = tmp.0.join("native.infapp");
    fs::write(&input, "fn main(){ print(19 + 23); }").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_inf"))
        .arg("build")
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .args(["--engine", "rust", "--ui", "none"])
        .output()
        .unwrap();
    assert!(ok(result).contains("rust application"));
    assert!(output
        .join(if cfg!(windows) {
            "program.exe"
        } else {
            "program"
        })
        .is_file());
    assert!(!output.join("ui").exists());
    assert_eq!(
        ok(cli(&["app-run", output.to_str().unwrap(), "--no-open"])),
        "42\n"
    );
}
