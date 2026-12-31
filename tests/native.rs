use infinite::{ir, native, run, run_ir, run_optimized};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);
struct TestDir(PathBuf);
impl TestDir {
    fn new() -> Self {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("inf-native-test-{}-{id}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn exe(&self) -> PathBuf {
        self.0.join(if cfg!(windows) {
            "program.exe"
        } else {
            "program"
        })
    }
}
impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn exec(path: &Path) -> std::process::Output {
    Command::new(path).output().unwrap()
}

#[test]
fn native_source_is_standalone_verified_and_escaped() {
    let source = "fn main(){print(\"literal { \\\" ; } \\\\ 世界\");}";
    let emitted = native::compile_source(source).unwrap();
    assert!(emitted.contains("fn inf_f0("));
    assert!(emitted.contains("MIT License"));
    assert!(!emitted.contains("enum Kind"));
    assert!(!emitted.contains("fn execute(module:"));
    let mut m = ir::compile("fn main(){print(1);}").unwrap();
    m.functions[0].code[0].kind = ir::Kind::Jump(usize::MAX);
    assert!(native::emit(&m).is_err());
}

#[test]
fn native_all_builtins_and_control_flow() {
    let source = include_str!("fixtures/native_conformance.infy");
    let expected = run(source).unwrap();
    assert_eq!(run_ir(source).unwrap(), expected);
    assert_eq!(run_optimized(source).unwrap(), expected);
    let dir = TestDir::new();
    let output = dir.exe();
    let input = dir.0.join("conformance.infy");
    fs::write(&input, source).unwrap();
    let build = Command::new(env!("CARGO_BIN_EXE_inf"))
        .arg("build")
        .arg(&input)
        .arg("-o")
        .arg(&output)
        .args(["--engine", "rust"])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let result = exec(&output);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
    assert!(result.stderr.is_empty());
    assert!(native::build(source, &output)
        .unwrap_err()
        .contains("already exists"));
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 2);
}

#[test]
fn native_additional_ode_conformance() {
    let source = include_str!("fixtures/native_additional_ode.infy");
    let expected = run(source).unwrap();
    assert_eq!(run_ir(source).unwrap(), expected);
    assert_eq!(run_optimized(source).unwrap(), expected);
    let dir = TestDir::new();
    native::build(source, &dir.exe()).unwrap();
    let result = exec(&dir.exe());
    assert!(result.status.success());
    assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
    assert!(result.stderr.is_empty());
}

#[test]
fn native_runtime_error_span_and_no_partial_stdout() {
    let source = "fn main(){print(\"uncommitted output\");print(1/0);}";
    let expected = run_optimized(source).unwrap_err();
    let dir = TestDir::new();
    native::build(source, &dir.exe()).unwrap();
    let output = exec(&dir.exe());
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        format!("error: {expected}\n")
    );
}

#[test]
fn native_recursion_limit() {
    let source = "fn f(){f();}fn main(){f();}";
    let expected = run_optimized(source).unwrap_err();
    let dir = TestDir::new();
    native::build(source, &dir.exe()).unwrap();
    let output = exec(&dir.exe());
    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains(&expected.message));
}

#[test]
fn native_build_cli_refuses_overwrite_and_bad_source() {
    let dir = TestDir::new();
    let source = dir.0.join("hello.infy");
    fs::write(&source, "fn main(){print(42);}").unwrap();
    fs::write(dir.exe(), "keep").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_inf"))
        .arg("build")
        .arg(&source)
        .arg("-o")
        .arg(dir.exe())
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert_eq!(fs::read(dir.exe()).unwrap(), b"keep");
    assert!(native::build("fn main(){print(unknown);}", &dir.0.join("bad")).is_err());
    assert!(!dir.0.join("bad").exists());
}

#[test]
fn native_emit_cli() {
    let result = Command::new(env!("CARGO_BIN_EXE_inf"))
        .args(["emit-rust", "examples/hello.infy"])
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(String::from_utf8(result.stdout)
        .unwrap()
        .contains("fn inf_f0("));
}

#[test]
fn native_instruction_limit() {
    let source = "fn main(){while true{}}";
    let expected = run_optimized(source).unwrap_err();
    let dir = TestDir::new();
    native::build(source, &dir.exe()).unwrap();
    let output = exec(&dir.exe());
    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains(&expected.message));
}

#[test]
fn native_aggregate_builtin_budget() {
    let source =
        r#"fn main(){let mut i=0;while i<100{ode.solve("0",[1.0],0.0,1.0,1,"rk4");i=i+1;}}"#;
    let expected = run_optimized(source).unwrap_err();
    let dir = TestDir::new();
    native::build(source, &dir.exe()).unwrap();
    let output = exec(&dir.exe());
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains(&expected.message));
}

#[test]
fn native_nominal_classes_and_general_recovery() {
    let source = include_str!("../examples/classes.infy");
    let expected = "Product(\"INFINITE Pro\", 10)\n12.5\n14\n142\n5\n";
    assert_eq!(run(source).unwrap(), expected);
    assert_eq!(run_ir(source).unwrap(), expected);
    assert_eq!(run_optimized(source).unwrap(), expected);
    let dir = TestDir::new();
    native::build(source, &dir.exe()).unwrap();
    let result = exec(&dir.exe());
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
}
