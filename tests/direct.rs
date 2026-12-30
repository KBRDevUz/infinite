use infinite::{direct, ir, optimizer};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);
// Linux may return ETXTBSY if a sibling test forks while another test has
// the generated image open for writing. Serialize these process fixtures;
// all execution assertions still run unchanged.
static PROCESS_FIXTURE: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "inf-direct-{}-{}",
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

fn module(source: &str) -> ir::Module {
    optimizer::optimize(&ir::compile(source).unwrap())
        .unwrap()
        .0
}

#[test]
fn elf_header_and_publish_without_overwrite() {
    let _guard = PROCESS_FIXTURE.lock().unwrap();
    let ir = module("fn main() { print(42); }");
    let image = direct::emit_linux_x64(&ir).unwrap();
    assert_eq!(&image[..7], b"\x7fELF\x02\x01\x01");
    assert_eq!(u16::from_le_bytes(image[18..20].try_into().unwrap()), 62);
    assert_eq!(u32::from_le_bytes(image[68..72].try_into().unwrap()), 5);
    assert_eq!(u32::from_le_bytes(image[124..128].try_into().unwrap()), 6);
    let temp = Temp::new();
    let output = temp.0.join("app");
    direct::build(&ir, &output).unwrap();
    assert_eq!(fs::read(&output).unwrap(), image);
    assert!(direct::build(&ir, &output).is_err());
    assert_eq!(fs::read(&output).unwrap(), image);
}

#[test]
fn unsupported_source_is_rejected_before_output() {
    let _guard = PROCESS_FIXTURE.lock().unwrap();
    let temp = Temp::new();
    let output = temp.0.join("app");
    for src in [
        "fn main() { print(1.5); }",
        "fn main() { print(int.factorial(4)); }",
        "fn main() { print(try { 1/0 } catch { 42 }); }",
    ] {
        assert!(direct::build(&module(src), &output).is_err(), "{src}");
        assert!(!output.exists());
    }
}

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64"),
    all(target_os = "macos", target_arch = "aarch64")
))]
#[test]
fn direct_execution_matches_reference_and_vm() {
    let _guard = PROCESS_FIXTURE.lock().unwrap();
    let temp = Temp::new();
    let source = r#"
        fn recurse(n: int) -> int {
            if n == 0 { return 1; }
            return n * recurse(n - 1);
        }
        fn difference(a: int, b: int) -> int { return a - b; }
        fn many(a: int, b: int, c: int, d: int, e: int) -> int {
            let x = recurse(a);
            return x + a + b + c + d + e;
        }
        fn main() {
            print(many(3, 5, 7, 11, 13));
            let mut n = 0;
            let mut sum = 0;
            while n < 10 { sum = sum + n; n = n + 1; }
            print(sum);
            print(recurse(6));
            print(difference(17, 26));
            print((-17) / 5);
            print((-17) % 5);
            print(-9223372036854775807 - 1);
            print(9223372036854775807);
            print(n >= 10 && sum != 0);
            print(n < 0 || !true);
        }
    "#;
    let output = temp.0.join("app.exe");
    direct::build_target(&module(source), &output, direct::Target::host().unwrap()).unwrap();
    let result = std::process::Command::new(output).output().unwrap();
    assert!(result.status.success(), "{:?}", result);
    let expected = infinite::run(source).unwrap();
    assert_eq!(expected, infinite::run_ir(source).unwrap());
    assert_eq!(expected, infinite::run_optimized(source).unwrap());
    assert_eq!(expected.as_bytes(), result.stdout);
}

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64"),
    all(target_os = "macos", target_arch = "aarch64")
))]
#[test]
fn direct_runtime_checks_arithmetic_and_quota_without_partial_output() {
    let _guard = PROCESS_FIXTURE.lock().unwrap();
    let temp = Temp::new();
    for (index, src) in [
        "fn main() { print(1); print(1/0); }",
        "fn main() { print(9223372036854775807 + 1); }",
        "fn main() { print((-9223372036854775807-1) % -1); }",
        "fn main() { while true { } }",
        "fn f() { f(); } fn main() { f(); }",
    ]
    .iter()
    .enumerate()
    {
        let output = temp.0.join(format!("app{index}.exe"));
        direct::build_target(&module(src), &output, direct::Target::host().unwrap()).unwrap();
        let result = std::process::Command::new(output).output().unwrap();
        assert!(!result.status.success(), "{src}");
        assert!(result.stdout.is_empty(), "{src}");
        assert!(String::from_utf8_lossy(&result.stderr).contains("native execution failed"));
    }
}

#[test]
fn cross_target_machine_images_and_fail_closed() {
    let ir = module("fn main() { print(42); }");
    let pe = direct::emit_windows_x64(&ir).unwrap();
    assert_eq!(&pe[..2], b"MZ");
    let header = u32::from_le_bytes(pe[60..64].try_into().unwrap()) as usize;
    assert_eq!(&pe[header..header + 4], b"PE\0\0");
    assert_eq!(
        u16::from_le_bytes(pe[header + 4..header + 6].try_into().unwrap()),
        0x8664
    );
    assert_eq!(
        u16::from_le_bytes(pe[header + 24..header + 26].try_into().unwrap()),
        0x20b
    );
    assert!(pe.windows(12).any(|bytes| bytes == b"GetStdHandle"));
    let apple = infinite::direct_arm::emit_macos_object(&ir).unwrap();
    assert_eq!(&apple[..4], &0xfeedfacfu32.to_le_bytes());
    assert_eq!(&apple[4..8], &0x0100000cu32.to_le_bytes());
    assert_eq!(&apple[12..16], &1u32.to_le_bytes());
    assert!(apple.windows(6).any(|bytes| bytes == b"_write"));
    let unsupported = module("fn main() { print(1.5); }");
    assert!(direct::emit_windows_x64(&unsupported).is_err());
    assert!(infinite::direct_arm::emit_macos_object(&unsupported).is_err());
}
