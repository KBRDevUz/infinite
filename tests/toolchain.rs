use infinite::{
    packages,
    project::{self, Project},
};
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
            "inf-toolchain-{}-{}",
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
fn missing_rust_fails_before_creating_native_output() {
    let temp = Temp::new();
    let output = temp.0.join("test.exe");
    let result = Command::new(env!("CARGO_BIN_EXE_inf"))
        .env("RUSTC", temp.0.join("missing-rustc"))
        .args(["build", "examples/hello.inf", "-o"])
        .arg(&output)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Rust compiler unavailable"));
    assert!(!output.exists());
    assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 0);
}

#[test]
fn native_check_does_not_publish_executable() {
    let result = Command::new(env!("CARGO_BIN_EXE_inf"))
        .args(["check-native", "examples/hello.inf"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("generated Rust checked"));
}

#[test]
fn bundled_libraries_install_and_execute_with_locked_dependencies() {
    let temp = Temp::new();
    let root = temp.0.join("app");
    project::new_project(&root).unwrap();
    for name in packages::BUNDLED {
        packages::builtin(&root, name).unwrap();
    }
    fs::write(
        root.join("src/main.inf"),
        r#"fn main(){
        print(mathx.distance2(0.0,0.0,3.0,4.0));
        print(mathx.sigmoid(0.0));
        print(mathx.midpoint(2.0,4.0));
        print(mathx.celsius_to_kelvin(0.0));
        print(textx.normalize(" HI "));
        print(textx.surround("a","[","]"));
        print(textx.is_blank(" "));
        print(textx.ends_and_starts("abc","a","c"));
        print(statsx.standard_error([1.0,1.0]));
        print(statsx.zscore(2.0,[1.0,2.0,3.0]));
        print(statsx.cosine_similarity([1.0,0.0],[1.0,0.0]));
        print(statsx.rmse([1.0],[1.0]));
    }"#,
    )
    .unwrap();
    let p = Project::load(&root).unwrap();
    let actual = p.run().unwrap();
    assert_eq!(actual, p.run_vm(false).unwrap());
    assert_eq!(actual, p.run_vm(true).unwrap());
    assert_eq!(
        actual,
        "5\n0.5\n3\n273.15\nhi\n[a]\ntrue\ntrue\n0\n0\n1\n0\n"
    );
    assert!(packages::builtin(&root, "mathx").is_err());
    fs::write(root.join("vendor/mathx/src/lib.inf"), "fn changed(){}").unwrap();
    assert!(Project::load(&root).is_err());
}

#[test]
fn package_hash_and_invalid_install_rejected() {
    assert!(packages::verify_hash(
        b"abc",
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    )
    .is_ok());
    assert!(packages::verify_hash(b"abc", &"0".repeat(64)).is_err());
    assert!(packages::verify_hash(b"abc", "wrong").is_err());
    let temp = Temp::new();
    let root = temp.0.join("app");
    project::new_project(&root).unwrap();
    let old = fs::read(root.join("inf.toml")).unwrap();
    let manifest = "[package]\nname = \"testlib\"\nversion = \"1.0.0\"\nkind = \"lib\"\n";
    assert!(project::install_library(&root, "../escape", manifest, "fn x() {}").is_err());
    assert!(project::install_library(&root, "testlib", manifest, "fn main() {}").is_err());
    assert_eq!(fs::read(root.join("inf.toml")).unwrap(), old);
    assert!(!root.join("vendor/testlib").exists());
    assert!(!root.join("inf.lock").exists());
}
