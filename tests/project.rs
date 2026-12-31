use infinite::project::{self, parse_manifest, Project};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "inf-project-tests-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn join(&self, p: &str) -> PathBuf {
        self.0.join(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn pkg(root: &Path, name: &str, kind: &str, entry: &str, dependencies: &str, code: &str) {
    fs::create_dir_all(root).unwrap();
    fs::write(root.join("inf.toml"),format!("[package]\nname = \"{name}\"\nversion = \"1.0.0\"\nkind = \"{kind}\"\nentry = \"{entry}\"\n[dependencies]\n{dependencies}")).unwrap();
    let source = root.join(entry);
    fs::create_dir_all(source.parent().unwrap()).unwrap();
    fs::write(source, code).unwrap();
}
fn demo(root: &Path) {
    pkg(
        root,
        "app",
        "bin",
        "src/main.infy",
        "calc = \"vendor/calc\"\n",
        "fn main(){let x=\"hi\";print(calc.label(move x));print(calc.answer());}",
    );
    pkg(&root.join("vendor/calc"),"calculator","lib","lib.infy","inner = \"inner\"\n","fn label(x:string)->string{return x+\"!\";}fn answer()->int{return inner.value()+helper();} fn helper()->int{return 2;}");
    pkg(
        &root.join("vendor/calc/inner"),
        "helper_lib",
        "lib",
        "src/lib.infy",
        "",
        "fn value()->int{return 40;}",
    );
}
#[test]
fn strict_manifest() {
    let m = parse_manifest(
        "[package]\nname=\"demo\"\nversion=\"1.2.3\"\n[dependencies]\nfoo=\"vendor/foo\"\n",
    )
    .unwrap();
    assert_eq!(m.entry, "src/main.infy");
    assert_eq!(m.dependencies["foo"], "vendor/foo");
    assert!(!m.library);
}
#[test]
fn malformed_manifest_rejected() {
    for value in [
        "[package]\nname=\"demo\"\nname=\"again\"\nversion=\"1.0.0\"",
        "[package]\nname=\"demo\"\nversion=\"01.0.0\"",
        "[package]\nname=\"demo\"\nversion=\"1.0.0\"\nunknown=\"x\"",
        "[package]\nname=\"demo\"\nversion=\"1.0.0\"\n[dependencies]\nmath=\"lib\"",
        "[package]\nname=\"demo\"\nversion=\"1.0.0\"\nentry=\"../secret.infy\"",
        "[package]\nname=\"demo\"\nversion=\"1.0.0\"\nentry=\"C:/secret.infy\"",
        "[package]\nname=\"demo\"\nversion=\"1.0.0\"\nentry=\"CON.infy\"",
        "[package]\nname=\"demo\"\nversion=\"1.0.0\"\n[dependencies]\na=\"../escape\"",
        "[package]\nname=\"demo\"\nversion=\"1.0.0\"\n[package]",
    ] {
        assert!(parse_manifest(value).is_err(), "{value}");
    }
}
#[test]
fn scaffold_and_refuse_overwrite() {
    let t = Temp::new();
    let p = t.join("demo");
    project::new_project(&p).unwrap();
    assert_eq!(
        Project::load(&p).unwrap().run().unwrap(),
        "Hello, INFINITE!\n"
    );
    assert!(project::new_project(&p).is_err());
    assert!(p.join("inf.toml").is_file());
}
#[test]
fn dependency_graph_and_all_vm_modes() {
    let t = Temp::new();
    demo(&t.0);
    assert!(Project::load(&t.0)
        .err()
        .unwrap()
        .contains("missing inf.lock"));
    let lock = project::lock(&t.0).unwrap();
    assert!(lock.contains("package calc.inner helper_lib 1.0.0"));
    assert_eq!(lock, project::lock(&t.0).unwrap());
    let p = Project::load(&t.join("inf.toml")).unwrap();
    assert_eq!(p.run().unwrap(), "hi!\n42\n");
    assert_eq!(p.run_vm(false).unwrap(), p.run().unwrap());
    assert_eq!(p.run_vm(true).unwrap(), p.run().unwrap());
    assert!(p.ir().unwrap().dump().contains("calc.inner.value"));
    assert!(p.source_map().contains("lib.infy"));
}
#[test]
fn dependency_change_invalidates_lock_and_refreshes() {
    let t = Temp::new();
    demo(&t.0);
    let a = project::lock(&t.0).unwrap();
    fs::write(
        t.join("vendor/calc/inner/src/lib.infy"),
        "fn value()->int{return 41;}",
    )
    .unwrap();
    assert!(Project::load(&t.0)
        .err()
        .unwrap()
        .contains("stale inf.lock"));
    let b = project::lock(&t.0).unwrap();
    assert_ne!(a, b);
    assert_eq!(Project::load(&t.0).unwrap().run().unwrap(), "hi!\n43\n");
}
#[test]
fn root_source_edit_does_not_change_lock() {
    let t = Temp::new();
    demo(&t.0);
    let a = project::lock(&t.0).unwrap();
    fs::write(
        t.join("src/main.infy"),
        "fn main(){print(calc.answer()+1);}",
    )
    .unwrap();
    assert_eq!(Project::load(&t.0).unwrap().run().unwrap(), "43\n");
    assert_eq!(project::lock(&t.0).unwrap(), a);
}
#[test]
fn invalid_lock_is_not_overwritten() {
    let t = Temp::new();
    demo(&t.0);
    fs::write(t.join("inf.lock"), "do not overwrite").unwrap();
    assert!(project::lock(&t.0).is_err());
    assert_eq!(
        fs::read_to_string(t.join("inf.lock")).unwrap(),
        "do not overwrite"
    );
}
#[test]
fn package_scope_and_diagnostics() {
    let t = Temp::new();
    demo(&t.0);
    fs::write(
        t.join("src/main.infy"),
        "fn main(){print(calc.inner.value());}",
    )
    .unwrap();
    assert!(project::lock(&t.0)
        .err()
        .unwrap()
        .contains("unresolved dependency"));
    fs::write(t.join("src/main.infy"), "fn main(){print(calc.answer());}").unwrap();
    fs::write(
        t.join("vendor/calc/lib.infy"),
        "fn answer()->int{return missing();}",
    )
    .unwrap();
    let error = project::lock(&t.0).unwrap_err();
    assert!(error.contains("lib.infy:1:"), "{error}");
    assert!(error.contains("unknown function"), "{error}");
}
#[test]
fn library_main_and_duplicate_paths() {
    let t = Temp::new();
    demo(&t.0);
    fs::write(t.join("vendor/calc/inner/src/lib.infy"), "fn main(){}").unwrap();
    assert!(project::lock(&t.0)
        .unwrap_err()
        .contains("cannot define main"));
    demo(&t.0);
    let p = t.join("inf.toml");
    let mut raw = fs::read_to_string(&p).unwrap();
    raw.push_str("duplicate = \"vendor/calc\"\n");
    fs::write(p, raw).unwrap();
    assert!(project::lock(&t.0)
        .unwrap_err()
        .contains("duplicate or cyclic"));
}
#[cfg(unix)]
#[test]
fn symlink_escape_rejected() {
    let t = Temp::new();
    let external = Temp::new();
    pkg(
        &external.0,
        "external",
        "lib",
        "lib.infy",
        "",
        "fn foo()->int{return 9;}",
    );
    pkg(
        &t.0,
        "app",
        "bin",
        "main.infy",
        "escape=\"escape\"\n",
        "fn main(){print(escape.foo());}",
    );
    std::os::unix::fs::symlink(&external.0, t.join("escape")).unwrap();
    assert!(project::lock(&t.0).unwrap_err().contains("escapes package"));
}
#[test]
fn project_cli_doctor_and_source_map() {
    let t = Temp::new();
    demo(&t.0);
    let cli = env!("CARGO_BIN_EXE_inf");
    let output = Command::new(cli)
        .arg("lock")
        .current_dir(&t.0)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let output = Command::new(cli)
        .arg("run-opt")
        .current_dir(&t.0)
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"hi!\n42\n");
    let doctor = Command::new(cli).arg("doctor").output().unwrap();
    assert!(doctor.status.success());
    assert!(String::from_utf8_lossy(&doctor.stdout).contains("Host:"));
    let map = Command::new(cli)
        .arg("source-map")
        .current_dir(&t.0)
        .output()
        .unwrap();
    assert!(map.status.success());
    assert!(String::from_utf8_lossy(&map.stdout).contains("main.infy"));
}
#[test]
fn compiled_project_with_nested_dependency_and_move() {
    let t = Temp::new();
    demo(&t.0);
    project::lock(&t.0).unwrap();
    let path = t.join(if cfg!(windows) { "demo.exe" } else { "demo" });
    let p = Project::load(&t.0).unwrap();
    p.build(&path).unwrap();
    let run = Command::new(&path).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8(run.stdout).unwrap(), p.run().unwrap());
}

#[cfg(not(unix))]
#[test]
fn symlink_escape_rejected() {
    // Symlink creation may require privileges on Windows; test lexical escape here.
    assert!(parse_manifest(
        "[package]\nname=\"demo\"\nversion=\"1.0.0\"\nentry=\"../../outside.infy\""
    )
    .is_err());
}

#[test]
fn generic_package_specialization_and_native() {
    let t = Temp::new();
    pkg(
        &t.0,
        "app",
        "bin",
        "main.infy",
        "tools = \"vendor/tools\"\n",
        "fn main(){print(tools.first::<string>(array.new::<string>(\"cross-package\")));}",
    );
    pkg(
        &t.join("vendor/tools"),
        "tools",
        "lib",
        "lib.infy",
        "nested = \"nested\"\n",
        "fn first<T>(a:array<T>)->T{return nested.first::<T>(a);}",
    );
    pkg(
        &t.join("vendor/tools/nested"),
        "nested",
        "lib",
        "lib.infy",
        "",
        "fn first<T>(a:array<T>)->T{return array.first::<T>(a);}",
    );
    project::lock(&t.0).unwrap();
    let p = Project::load(&t.0).unwrap();
    let expected = "cross-package\n";
    assert_eq!(p.run().unwrap(), expected);
    assert_eq!(p.run_vm(false).unwrap(), expected);
    assert_eq!(p.run_vm(true).unwrap(), expected);
    let executable = t.join(if cfg!(windows) {
        "generic.exe"
    } else {
        "generic"
    });
    p.build(&executable).unwrap();
    let output = Command::new(executable).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, expected.as_bytes());
}

#[test]
fn nominal_records_across_linked_packages_have_distinct_ids() {
    let t = Temp::new();
    pkg(
        &t.0,
        "app",
        "bin",
        "main.infy",
        "lib = \"vendor/lib\"\n",
        "record Item { x:int; } fn main(){let a=Item(7);let b=lib.item();print(a.x);print(b.x);}",
    );
    pkg(
        &t.join("vendor/lib"),
        "lib",
        "lib",
        "lib.infy",
        "",
        "record Item{x:string;} fn item()->Item{return Item(\"linked\");}",
    );
    project::lock(&t.0).unwrap();
    let p = Project::load(&t.0).unwrap();
    assert_eq!(p.run().unwrap(), "7\nlinked\n");
    assert_eq!(p.run_vm(false).unwrap(), p.run().unwrap());
    assert_eq!(p.run_vm(true).unwrap(), p.run().unwrap());
}
