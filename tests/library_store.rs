use infinite::digest::sha256;
use std::fs;
use std::process::Command;

#[test]
fn explicit_offline_sync_verifies_and_repairs_only_requested_libraries() {
    let root = std::env::temp_dir().join(format!("inf-store-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let cli = |args: &[&str], ok: bool| {
        let result = Command::new(env!("CARGO_BIN_EXE_inf"))
            .current_dir(&root)
            .env("INFINITE_STATE_DIR", root.join("state"))
            .env("INFINITE_CACHE_MODE", "offline")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(result.status.success(), ok, "{args:?}: {result:?}");
        String::from_utf8(result.stdout).unwrap()
    };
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
        cli(&["cache", "import", "snapshot", &sha256(data.as_bytes())], true);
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
