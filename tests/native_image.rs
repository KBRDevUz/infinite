#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64"),
    all(target_os = "macos", target_arch = "aarch64")
))]
mod host {
    use std::{
        fs,
        path::PathBuf,
        process::Command,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    const SOURCE: &str = include_str!("../examples/native_full.inf");
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "inf-native-image-{}-{}",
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
    fn build(source: &str, temp: &Temp) -> PathBuf {
        let input = temp.0.join("main.inf");
        let output = temp.0.join("program.exe");
        fs::write(&input, source).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_inf"))
            .arg("build-native")
            .arg(&input)
            .arg("-o")
            .arg(&output)
            .env("RUSTC", temp.0.join("not-a-compiler"))
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        fs::remove_file(input).unwrap();
        output
    }
    #[test]
    fn standalone_runtime_assisted_native_all_concrete_types() {
        let temp = Temp::new();
        let program = build(SOURCE, &temp);
        let expected = infinite::run(SOURCE).unwrap();
        assert_eq!(expected, infinite::run_ir(SOURCE).unwrap());
        assert_eq!(expected, infinite::run_optimized(SOURCE).unwrap());
        let result = Command::new(&program)
            .env("RUSTC", "nonexistent")
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(result.stdout, expected.as_bytes());
    }
    #[test]
    fn standalone_native_error_has_no_partial_output_and_no_overwrite() {
        let temp = Temp::new();
        let program = build("fn main() { print(1); print(1/0); }", &temp);
        let result = Command::new(&program).output().unwrap();
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert!(!result.stderr.is_empty());
        let input = temp.0.join("main.inf");
        fs::write(&input, "fn main() { print(2); }").unwrap();
        let before = fs::read(&program).unwrap();
        let another = Command::new(env!("CARGO_BIN_EXE_inf"))
            .arg("build-native")
            .arg(&input)
            .arg("-o")
            .arg(&program)
            .output()
            .unwrap();
        assert!(!another.status.success());
        assert_eq!(fs::read(program).unwrap(), before);
    }
}
