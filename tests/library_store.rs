use infinite::digest::sha256;
use std::fs;
use std::process::Command;

fn run(root: &std::path::Path, args: &[&str], ok: bool) -> String {
    let result = Command::new(env!("CARGO_BIN_EXE_inf"))
        .current_dir(root)
        .env("INFINITE_STATE_DIR", root.join("state"))
        .env("INFINITE_CACHE_MODE", "offline")
        .args(args)
        .output()
        .unwrap();
    assert_eq!(result.status.success(), ok, "{args:?}: {result:?}");
    String::from_utf8(result.stdout).unwrap()
}

#[test]
fn explicit_offline_sync_verifies_and_repairs_only_requested_libraries() {
    let root = std::env::temp_dir().join(format!("inf-store-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let cli = |args: &[&str], ok: bool| run(&root, args, ok);
    let source = root.join("demo.infy");
    fs::write(
        &source,
        "use geomx; fn main(){ print(geomx.rectangle_area(3.0, 4.0) == 12.0); }",
    )
    .unwrap();
    assert!(cli(&["lib", "deps", "demo.infy"], true).contains("missing"));
    cli(&["lib", "sync", "demo.infy"], false);
    for data in [
        include_str!("../packages/geomx/inf.toml"),
        include_str!("../packages/geomx/src/lib.infy"),
    ] {
        let data = data.replace("\r\n", "\n");
        fs::write(root.join("snapshot"), &data).unwrap();
        let digest = sha256(data.as_bytes());
        cli(&["cache", "import", "snapshot", &digest], true);
    }
    fs::write(root.join("bad.infy"), "use geomx; use unknown; fn main(){}").unwrap();
    cli(&["lib", "sync", "bad.infy"], false);
    cli(&["lib", "verify", "geomx"], false);
    cli(&["run", "demo.infy"], false);
    cli(&["lib", "sync", "demo.infy"], true);
    cli(&["lib", "verify", "geomx"], true);
    let snapshot = root.join("state/libraries/geomx.inf-lib");
    fs::write(&snapshot, "truncated").unwrap();
    cli(&["lib", "verify", "geomx"], false);
    cli(&["run", "demo.infy"], false);
    cli(&["lib", "update", "geomx"], true);
    cli(&["cache", "clear", "--yes"], true);
    cli(&["lib", "sync", "demo.infy"], true);
    assert_eq!(cli(&["run", "demo.infy"], true).trim(), "true");
    cli(&["lib", "install", "../geomx"], false);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn pinned_pages_update_rejects_partial_downloads_and_downgrades() {
    let root = std::env::temp_dir().join(format!("inf-pages-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let cli = |args: &[&str], ok: bool| run(&root, args, ok);
    let cache = |data: &str| {
        let digest = sha256(data.as_bytes());
        fs::write(root.join("object"), data).unwrap();
        cli(&["cache", "import", "object", &digest], true);
        digest
    };
    let manifest = include_str!("../packages/geomx/inf.toml").replace("\r\n", "\n");
    let code = include_str!("../packages/geomx/src/lib.infy").replace("\r\n", "\n");
    cache(&manifest);
    cache(&code);
    cli(&["lib", "install", "geomx"], true);
    let path = root.join("state/libraries/geomx.inf-lib");
    let original = fs::read(&path).unwrap();
    let next = "999.0.0";
    let version = manifest
        .lines()
        .find_map(|line| line.strip_prefix("version = "))
        .unwrap()
        .trim_matches('"');
    let manifest_hash = cache(&manifest.replace(version, next));
    let source = code.replace(version, next);
    let hash = sha256(source.as_bytes());
    let url = format!("https://kbrdevuz.github.io/infinite/packages/geomx/{next}");
    let pin = cache(&format!(
        "INFINITE-REGISTRY 1\ngeomx\t{next}\t{url}\t{manifest_hash}\t{hash}\n"
    ));
    let update = ["lib", "update", "geomx", next, pin.as_str()];
    cli(&update, false);
    assert_eq!(fs::read(&path).unwrap(), original);
    cache(&source);
    cli(&update, true);
    cli(&["lib", "verify", "geomx"], true);
    let upgraded = fs::read(&path).unwrap();
    assert_ne!(upgraded, original);
    cli(&["lib", "update", "geomx"], false);
    assert_eq!(fs::read(&path).unwrap(), upgraded);
    fs::remove_dir_all(root).unwrap();
}
