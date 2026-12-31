use infinite::{
    digest::sha256,
    state::{Cache, CrashStore, StatePaths, CACHE_OBJECT_LIMIT},
};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "inf-state-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn state(&self) -> StatePaths {
        StatePaths::at(self.0.join("state")).unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn cli(temp: &Temp) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_inf"));
    command.env("INFINITE_STATE_DIR", &temp.state().root);
    command
}

#[test]
fn cache_requires_exact_pins_and_recovers_corruption() {
    let temp = Temp::new();
    let paths = temp.state().initialize().unwrap();
    let cache = Cache::open(&paths).unwrap();
    let data = b"verified package source";
    let hash = sha256(data);
    assert!(cache.get(&hash, 100).unwrap().is_none());
    assert!(cache.put(&"0".repeat(64), data).is_err());
    cache.put(&hash, data).unwrap();
    assert_eq!(cache.get(&hash.to_uppercase(), 100).unwrap().unwrap(), data);
    assert!(cache.get(&hash, 2).is_err());
    let file = paths.cache.join(format!("{hash}.blob"));
    fs::write(&file, b"tampered").unwrap();
    assert!(cache.get(&hash, CACHE_OBJECT_LIMIT).is_err());
    assert!(cache.verify().is_err());
    cache.put(&hash, data).unwrap();
    assert!(cache.verify().unwrap().contains("1 valid"));
    assert!(cache.get("../not-a-hash", 100).is_err());
    fs::write(paths.cache.join("user-notes.txt"), b"preserve").unwrap();
    assert_eq!(cache.prune(true).unwrap(), 1);
    assert!(!file.exists());
    assert_eq!(
        fs::read(paths.cache.join("user-notes.txt")).unwrap(),
        b"preserve"
    );
}

#[test]
fn cache_eviction_respects_count_limit() {
    let temp = Temp::new();
    let cache = Cache::open(&temp.state()).unwrap();
    for i in 0..260 {
        let content = format!("package {i}");
        cache
            .put(&sha256(content.as_bytes()), content.as_bytes())
            .unwrap();
    }
    assert_eq!(cache.list().unwrap().lines().count(), 256);
    assert!(cache.verify().unwrap().contains("256 valid"));
}

#[test]
fn managed_state_rejects_symlink_root_or_entry() {
    let temp = Temp::new();
    let paths = temp.state().initialize().unwrap();
    let cache = Cache::open(&paths).unwrap();
    let hash = sha256(b"target");
    let outside = temp.0.join("outside");
    fs::write(&outside, b"target").unwrap();
    let link = paths.cache.join(format!("{hash}.blob"));
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    #[cfg(windows)]
    if std::os::windows::fs::symlink_file(&outside, &link).is_err() {
        // Some Windows hosts lack symlink privilege; a directory is still
        // a non-regular entry and must be refused.
        fs::create_dir(&link).unwrap();
    }
    assert!(cache.get(&hash, 100).is_err());
    assert!(cache.put(&hash, b"target").is_err());
    assert!(cache.verify().is_err());
    assert_eq!(cache.prune(true).unwrap(), 0);
    assert_eq!(fs::read(outside).unwrap(), b"target");
    assert!(fs::symlink_metadata(link).is_ok());
    #[cfg(unix)]
    {
        let redirected = temp.0.join("redirect");
        std::os::unix::fs::symlink(&paths.root, &redirected).unwrap();
        assert!(StatePaths::at(redirected).unwrap().initialize().is_err());
    }
    assert!(StatePaths::at(PathBuf::from("../relative")).is_err());
}

#[test]
fn reports_are_local_and_cleanup_preserves_unknown_files() {
    let temp = Temp::new();
    let paths = temp.state().initialize().unwrap();
    let store = CrashStore::open(&paths).unwrap();
    let path = store.report("test-failure", "sanitized context").unwrap();
    let name = path.file_name().unwrap().to_str().unwrap();
    let text = store.show(name).unwrap();
    assert!(text.contains("Kind: test-failure"));
    assert!(text.contains("Version:"));
    assert!(store.show("../outside").is_err());
    assert!(store.report("bad\nkind", "x").is_err());
    fs::write(paths.crashdumps.join("my-report.txt"), b"keep").unwrap();
    assert_eq!(store.prune(true).unwrap(), 1);
    assert!(paths.crashdumps.join("my-report.txt").exists());
}

#[test]
fn panic_probe() {
    if std::env::var_os("INFINITE_TEST_PANIC_PROBE").is_some() {
        infinite::state::install_panic_hook();
        panic!("private probe payload must not be written to disk");
    }
}

#[test]
fn actual_panic_produces_redacted_crash_report() {
    let temp = Temp::new();
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "panic_probe", "--nocapture"])
        .env("INFINITE_STATE_DIR", &temp.state().root)
        .env("INFINITE_CRASH_REPORTS", "1")
        .env_remove("INFINITE_MINIDUMP")
        .env("INFINITE_TEST_PANIC_PROBE", "1")
        .output()
        .unwrap();
    assert!(!status.status.success());
    let store = CrashStore::open(&temp.state()).unwrap();
    let list = store.list().unwrap();
    let name = list.lines().next().unwrap().split('\t').next().unwrap();
    let text = store.show(name).unwrap();
    assert!(text.contains("Kind: rust-panic"));
    assert!(!text.contains("private probe payload"));
    assert!(!text.contains(&temp.0.display().to_string()));
}

#[test]
fn cli_offline_registry_is_verified_without_transport() {
    let temp = Temp::new();
    let data = b"INFINITE-REGISTRY 1\ncalc\t1.0.0\thttps://invalid.example/calc\t0000000000000000000000000000000000000000000000000000000000000000\t1111111111111111111111111111111111111111111111111111111111111111\n";
    let path = temp.0.join("index.tsv");
    fs::write(&path, data).unwrap();
    let hash = sha256(data);
    let result = cli(&temp)
        .args(["cache", "import"])
        .arg(&path)
        .arg(&hash)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let command = |pin: &str| {
        cli(&temp)
            .env("INFINITE_CACHE_MODE", "offline")
            .args(["pkg", "registry", "https://invalid.example/index.tsv", pin])
            .output()
            .unwrap()
    };
    assert_eq!(command(&hash).stdout, b"calc\t1.0.0\n");
    let missing = command(&"2".repeat(64));
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("Offline cache miss"));
    let paths = temp.state().initialize().unwrap();
    fs::write(paths.cache.join(format!("{hash}.blob")), b"corrupt").unwrap();
    let corrupted = command(&hash);
    assert!(!corrupted.status.success());
    assert!(String::from_utf8_lossy(&corrupted.stderr).contains("SHA-256 mismatch"));
}

#[cfg(windows)]
#[test]
fn explicit_windows_snapshot_is_real_minidump() {
    let temp = Temp::new();
    let denied = cli(&temp).args(["diagnostics", "dump"]).output().unwrap();
    assert!(!denied.status.success());
    let result = cli(&temp)
        .args(["diagnostics", "dump", "--consent"])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let paths = temp.state().initialize().unwrap();
    let dump = fs::read_dir(paths.crashdumps)
        .unwrap()
        .flatten()
        .find(|file| file.path().extension().is_some_and(|ext| ext == "dmp"))
        .unwrap();
    let bytes = fs::read(dump.path()).unwrap();
    assert!(bytes.starts_with(b"MDMP"));
}

#[test]
fn cache_prunes_abandoned_publication_without_touching_recent_or_unknown_files() {
    let temp = Temp::new();
    let paths = temp.state().initialize().unwrap();
    let cache = Cache::open(&paths).unwrap();
    let abandoned = paths.cache.join("pending-1-2-3");
    let recent = paths.cache.join("pending-4-5-6");
    let unknown = paths.cache.join("pending-user-notes");
    fs::write(&recent, b"in progress").unwrap();
    fs::write(&unknown, b"preserve").unwrap();
    let file = fs::File::create(&abandoned).unwrap();
    file.set_times(
        fs::FileTimes::new()
            .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(172_800)),
    )
    .unwrap();
    drop(file);
    assert_eq!(cache.prune(false).unwrap(), 1);
    assert!(!abandoned.exists());
    assert!(recent.exists());
    assert!(unknown.exists());
}

#[cfg(unix)]
#[test]
fn malformed_cache_mode_fails_before_transport() {
    use std::os::unix::ffi::OsStringExt;
    let temp = Temp::new();
    let invalid_mode = std::ffi::OsString::from_vec(vec![255]);
    let output = cli(&temp)
        .env("INFINITE_CACHE_MODE", invalid_mode)
        .args([
            "pkg",
            "registry",
            "https://invalid.example/index.tsv",
            &"1".repeat(64),
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("must be valid Unicode"));
}
