#![cfg(any(target_os = "windows", target_os = "linux", target_os = "macos"))]
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "inf-app-image-{}-{}",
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
fn cli() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_inf"));
    c.env("RUSTC", "unavailable-rustc").env("PATH", "");
    c
}
fn ok(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}
fn run(path: &Path, args: &[&str]) -> Output {
    Command::new(path)
        .args(args)
        .env("RUSTC", "unavailable-rustc")
        .output()
        .unwrap()
}
fn filename(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_owned()
    }
}
#[test]
fn desktop_examples_single_file_with_no_rustc_or_source() {
    let dir = Temp::new();
    for (name, args, expected) in [
        (
            "calculator",
            vec![
                "--events", "digit7", "true", "plus", "true", "digit5", "true", "equal", "true",
            ],
            " 12\n",
        ),
        (
            "typing-practice",
            vec![
                "--event",
                "type_sentence",
                "00060000practice makes progress",
            ],
            "4 WPM | 100% accuracy",
        ),
        // Every third drop uses the same shape; fill columns 2/3 and match three in column 1.
        (
            "block-shift",
            vec![
                "--events", "c1", "true", "c2", "true", "c3", "true", "c1", "true", "c2", "true",
                "c3", "true", "c1", "true",
            ],
            " 30\n",
        ),
    ] {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples/desktop")
            .join(name);
        let project = dir.0.join(name);
        fs::create_dir_all(project.join("ui")).unwrap();
        fs::copy(source.join("main.infy"), project.join("main.infinite")).unwrap();
        fs::copy(
            source.join("ui/native.conf"),
            project.join("ui/native.conf"),
        )
        .unwrap();
        let image = dir.0.join(filename(&format!("{name}-app")));
        let res = cli()
            .arg("build")
            .arg(project.join("main.infinite"))
            .arg("-o")
            .arg(&image)
            .args(["--engine", "infinite", "--ui", "native"])
            .output()
            .unwrap();
        assert!(ok(res).contains("no rustc"));
        #[cfg(windows)]
        {
            let bytes = fs::read(&image).unwrap();
            let pe = u32::from_le_bytes(bytes[60..64].try_into().unwrap()) as usize;
            assert_eq!(&bytes[pe..pe + 4], b"PE\0\0");
            assert_eq!(
                u16::from_le_bytes(bytes[pe + 92..pe + 94].try_into().unwrap()),
                2,
                "desktop image must use Windows GUI subsystem"
            );
        }
        #[cfg(not(target_os = "macos"))]
        {
            let host = fs::metadata(env!("CARGO_BIN_EXE_inf-app-host"))
                .unwrap()
                .len();
            assert!(fs::metadata(&image).unwrap().len() >= host);
            assert!(fs::metadata(&image).unwrap().len() < host + 2_200_000);
        }
        fs::remove_dir_all(&project).unwrap();
        assert!(ok(run(&image, &["--describe"])).contains("Native form"));
        assert!(ok(run(&image, &args)).contains(expected), "{name}");
        assert!(!run(&image, &["--event", "not_allowed", "true"])
            .status
            .success());
        assert!(!run(&image, &["--events", "invalid"]).status.success());
        assert!(!run(&image, &["shell"]).status.success());
        if name == "calculator" {
            assert!(ok(run(
                &image,
                &["--events", "digit7", "true", "equal", "true", "digit5", "true"]
            ))
            .contains(" 5\n"));
            assert!(ok(run(
                &image,
                &[
                    "--events", "digit7", "true", "divide", "true", "digit0", "true", "equal",
                    "true"
                ]
            ))
            .contains("Error"));
            #[cfg(not(target_os = "macos"))]
            {
                let mut bytes = fs::read(&image).unwrap();
                let n = bytes.len();
                bytes[n - 89] ^= 1;
                fs::write(&image, bytes).unwrap();
                let failed = run(&image, &["--describe"]);
                assert!(!failed.status.success());
                assert!(String::from_utf8_lossy(&failed.stderr).contains("checksum"));
            }
            #[cfg(target_os = "macos")]
            assert!(Command::new("/usr/bin/codesign")
                .args(["--verify", "--strict"])
                .arg(&image)
                .status()
                .unwrap()
                .success());
        }
    }
}
#[test]
fn bundle_defaults_to_infinite_native_and_rejects_bad_signature() {
    let dir = Temp::new();
    let ui = dir.0.join("ui");
    fs::create_dir(&ui).unwrap();
    let src = dir.0.join("main.infy");
    fs::write(&src, include_str!("../examples/native_counter/main.infy")).unwrap();
    let config = include_str!("../examples/native_counter/ui/native.conf");
    fs::write(ui.join("native.conf"), config).unwrap();
    let bundle = dir.0.join("app.infapp");
    assert!(ok(cli()
        .arg("build")
        .arg(&src)
        .arg("-o")
        .arg(&bundle)
        .output()
        .unwrap())
    .contains("infinite application (native UI)"));
    assert!(!bundle.join("ui/index.html").exists());
    assert!(
        !bundle.join("runtime").exists(),
        "native bundle must not duplicate the full CLI"
    );
    assert!(ok(run(
        &bundle.join(filename("program")),
        &["--event", "increment", "true"]
    ))
    .contains(" 1\n"));
    fs::write(
        ui.join("native.conf"),
        config.replace("increment\tincrement\tbool", "increment\tincrement\tint"),
    )
    .unwrap();
    let bad = dir.0.join(filename("bad"));
    assert!(!cli()
        .arg("build")
        .arg(&src)
        .arg("-o")
        .arg(&bad)
        .output()
        .unwrap()
        .status
        .success());
    assert!(!bad.exists());
}
