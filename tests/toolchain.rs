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
fn explicit_rust_engine_fails_before_creating_output_without_rustc() {
    let temp = Temp::new();
    let output = temp.0.join("test.exe");
    let result = Command::new(env!("CARGO_BIN_EXE_inf"))
        .env("RUSTC", temp.0.join("missing-rustc"))
        .args(["build", "examples/hello.infy", "-o"])
        .arg(&output)
        .args(["--engine", "rust"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Rust compiler unavailable"));
    assert!(!output.exists());
    assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 0);
}

#[test]
fn default_build_executes_without_rust_toolchain() {
    let temp = Temp::new();
    let output = temp.0.join("hello.exe");
    let cli = env!("CARGO_BIN_EXE_inf");
    let result = Command::new(cli)
        .env("RUSTC", temp.0.join("missing-rustc"))
        .env("CARGO", temp.0.join("missing-cargo"))
        .env("PATH", "")
        .args(["build", "examples/hello.infy", "-o"])
        .arg(&output)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let expected = Command::new(cli)
        .args(["run", "examples/hello.infy"])
        .output()
        .unwrap();
    let actual = Command::new(output).env("PATH", "").output().unwrap();
    assert!(expected.status.success() && actual.status.success());
    assert_eq!(expected.stdout, actual.stdout);
}

#[test]
fn native_check_does_not_publish_executable() {
    let result = Command::new(env!("CARGO_BIN_EXE_inf"))
        .args(["check-native", "examples/hello.infy"])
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
        root.join("src/main.infy"),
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
    fs::write(root.join("vendor/mathx/src/lib.infy"), "fn changed(){}").unwrap();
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

#[test]
fn package_update_remove_and_reinstall_preserve_previous_files() {
    let temp = Temp::new();
    let root = temp.0.join("app");
    project::new_project(&root).unwrap();
    let manifest = |version: &str| {
        format!("[package]\nname = \"calc\"\nversion = \"{version}\"\nkind = \"lib\"\n")
    };
    project::install_library(
        &root,
        "calc",
        &manifest("1.0.0"),
        "fn value()->int { return 1; }",
    )
    .unwrap();
    fs::write(
        root.join("src/main.infy"),
        "fn main(){ print(calc.value()); }",
    )
    .unwrap();
    let previous = fs::read(root.join("vendor/calc/src/lib.infy")).unwrap();
    let old_manifest = fs::read(root.join("inf.toml")).unwrap();
    let old_lock = fs::read(root.join("inf.lock")).unwrap();
    assert!(project::remove_library(&root, "calc").is_err());
    assert!(project::update_library(
        &root,
        "calc",
        &manifest("2.0.0"),
        "fn value()->string { return \"x\"; }"
    )
    .is_ok());
    assert_eq!(Project::load(&root).unwrap().run().unwrap(), "x\n");
    assert_eq!(
        fs::read(root.join("vendor/calc/src/lib.infy")).unwrap(),
        previous
    );
    let updated_manifest = fs::read(root.join("inf.toml")).unwrap();
    let updated_lock = fs::read(root.join("inf.lock")).unwrap();
    assert_ne!(updated_manifest, old_manifest);
    assert_ne!(updated_lock, old_lock);
    assert!(project::update_library(&root, "calc", &manifest("3.0.0"), "fn missing(){}").is_err());
    assert_eq!(fs::read(root.join("inf.toml")).unwrap(), updated_manifest);
    assert_eq!(fs::read(root.join("inf.lock")).unwrap(), updated_lock);
    assert!(project::installed_libraries(&root)
        .unwrap()
        .contains("calc\tcalc\t2.0.0\t"));
    fs::write(root.join("src/main.infy"), "fn main(){}").unwrap();
    project::remove_library(&root, "calc").unwrap();
    assert!(project::installed_libraries(&root).unwrap().is_empty());
    project::install_library(
        &root,
        "calc",
        &manifest("1.0.0"),
        "fn value()->int { return 1; }",
    )
    .unwrap();
    assert!(project::installed_libraries(&root)
        .unwrap()
        .contains("1.0.0"));
    assert_eq!(
        fs::read(root.join("vendor/calc/src/lib.infy")).unwrap(),
        previous
    );
}

#[test]
fn package_update_refuses_stale_lock_and_different_package_identity() {
    let temp = Temp::new();
    let root = temp.0.join("app");
    project::new_project(&root).unwrap();
    packages::builtin(&root, "mathx").unwrap();
    let old = fs::read(root.join("inf.toml")).unwrap();
    let other = "[package]\nname = \"other\"\nversion = \"1.0.0\"\nkind = \"lib\"\n";
    assert!(project::update_library(&root, "mathx", other, "fn x(){}").is_err());
    fs::write(root.join("vendor/mathx/src/lib.infy"), "fn x(){}").unwrap();
    assert!(project::remove_library(&root, "mathx").is_err());
    assert_eq!(fs::read(root.join("inf.toml")).unwrap(), old);
}

#[test]
fn pinned_registry_checks_exact_versions_and_rejects_invalid_entries() {
    let digest = "a".repeat(64);
    let row = |name: &str, version: &str, url: &str| {
        format!("{name}\t{version}\t{url}\t{digest}\t{digest}\n")
    };
    let text = format!(
        "INFINITE-REGISTRY 1\n{}{}",
        row("calc", "2.0.0", "https://example.org/calc/v2"),
        row("calc", "1.0.0", "https://example.org/calc/v1")
    );
    let hash = infinite::digest::sha256(text.as_bytes());
    let registry = packages::Registry::parse(&text, &hash).unwrap();
    assert_eq!(registry.list(), "calc\t1.0.0\ncalc\t2.0.0\n");
    assert!(registry.get("calc", "3.0.0").is_none());
    assert_eq!(
        registry.get("calc", "1.0.0").unwrap().url,
        "https://example.org/calc/v1"
    );
    assert!(packages::Registry::parse(&text, &"0".repeat(64)).is_err());
    for bad in [
        format!(
            "{text}{}",
            row("calc", "1.0.0", "https://example.org/other")
        ),
        format!(
            "INFINITE-REGISTRY 1\n{}",
            row("calc", "1.0.0", "http://example.org")
        ),
        format!(
            "INFINITE-REGISTRY 1\n{}",
            row("calc", "latest", "https://example.org")
        ),
        format!(
            "INFINITE-REGISTRY 1\n{}",
            row("calc", "1.0.0", "https://user@example.org")
        ),
        "INFINITE-REGISTRY 1\ncalc\t1.0.0\n".into(),
    ] {
        assert!(
            packages::Registry::parse(&bad, &infinite::digest::sha256(bad.as_bytes())).is_err()
        );
    }
    let temp = Temp::new();
    let index = temp.0.join("registry.tsv");
    fs::write(&index, &text).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_inf"))
        .arg("pkg")
        .arg("registry")
        .arg(&index)
        .arg(&hash)
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), registry.list());
    assert!(registry
        .install(&temp.0, "calc", "calc", "3.0.0", false)
        .is_err());
}

#[test]
fn extended_bundled_libraries_execute_all_new_exports() {
    let temp = Temp::new();
    let root = temp.0.join("app");
    project::new_project(&root).unwrap();
    for name in ["geomx", "unitsx", "decimalx", "vectorx"] {
        packages::builtin(&root, name).unwrap();
    }
    fs::write(
        root.join("src/main.infy"),
        r#"fn main() {
        print(geomx.rectangle_area(2.0,3.0));
        print(geomx.circle_area(0.0));
        print(geomx.triangle_area(3.0,4.0));
        print(geomx.distance3(3.0,4.0,12.0));
        print(unitsx.km_to_m(2.0));
        print(unitsx.m_to_km(500.0));
        print(unitsx.celsius_to_fahrenheit(0.0));
        print(unitsx.fahrenheit_to_celsius(32.0));
        print(decimalx.ratio_percent(decimal.parse("1"),decimal.parse("4"),2));
        print(decimalx.percent_of(decimal.parse("200"),decimal.parse("15"),2));
        print(decimalx.average(decimal.parse("2"),decimal.parse("3"),2));
        print(decimalx.minor_units(decimal.parse("1.125"),2));
        print(vectorx.squared_norm([3.0,4.0]));
        print(vectorx.euclidean_distance([0.0,0.0],[3.0,4.0]));
        print(vectorx.unit_vector([0.0,2.0]));
        print(vectorx.projection_length([1.0,2.0],[0.0,1.0]));
        print(try { geomx.circle_area(-1.0) } catch { 42.0 });
    }"#,
    )
    .unwrap();
    let project = Project::load(&root).unwrap();
    let result = project.run().unwrap();
    assert_eq!(result, project.run_vm(false).unwrap());
    assert_eq!(result, project.run_vm(true).unwrap());
    assert_eq!(
        result,
        "6\n0\n6\n13\n2000\n0.5\n32\n0\n25\n30\n2.5\n1.12\n25\n5\n[0, 1]\n2\n42\n"
    );
}

#[test]
fn source_suffixes_are_equivalent_and_legacy_suffix_is_rejected() {
    let temp = Temp::new();
    let primary = temp.0.join("my sample.infy");
    let alternate = temp.0.join("my sample.infinite");
    let legacy = temp.0.join("my sample.inf");
    let wrong = temp.0.join("my sample.txt");
    let source = "fn main() { print(42); }";
    for path in [&primary, &alternate, &legacy, &wrong] {
        fs::write(path, source).unwrap();
    }
    for mode in ["run", "run-ir", "run-opt", "check", "ir", "ir-opt"] {
        let invoke = |path: &std::path::Path| {
            Command::new(env!("CARGO_BIN_EXE_inf"))
                .arg(mode)
                .arg(path)
                .output()
                .unwrap()
        };
        let a = invoke(&primary);
        let b = invoke(&alternate);
        assert!(a.status.success(), "{}", String::from_utf8_lossy(&a.stderr));
        assert!(b.status.success(), "{}", String::from_utf8_lossy(&b.stderr));
        assert_eq!(a.stdout, b.stdout, "{mode}");
        for path in [&legacy, &wrong] {
            let rejected = invoke(path);
            assert!(!rejected.status.success(), "{mode}");
            assert!(String::from_utf8_lossy(&rejected.stderr).contains(".infinite"));
        }
    }
    let root = temp.0.join("demo");
    project::new_project(&root).unwrap();
    let manifest = root.join("inf.toml");
    let original = fs::read_to_string(&manifest).unwrap();
    assert!(root.join("src/main.infy").is_file());
    assert!(!root.join("src/main.inf").exists());
    fs::rename(root.join("src/main.infy"), root.join("src/main.infinite")).unwrap();
    fs::write(
        &manifest,
        original.replace("src/main.infy", "src/main.infinite"),
    )
    .unwrap();
    assert!(Project::load(&root).unwrap().run().is_ok());
    fs::rename(root.join("src/main.infinite"), root.join("src/main.inf")).unwrap();
    fs::write(&manifest, original.replace("src/main.infy", "src/main.inf")).unwrap();
    assert!(Project::load(&root).is_err());
}
