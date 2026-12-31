//! Opt-in Linux namespace isolation for one .inf source file.
//! Fail closed when the necessary host utilities or namespaces are unavailable.
use std::path::Path;

#[cfg(target_os = "linux")]
pub fn run(source: &Path) -> Result<(), String> {
    use std::{env, process::Command};

    if source.extension().and_then(|s| s.to_str()) != Some("inf")
        || !std::fs::symlink_metadata(source)
            .is_ok_and(|m| m.file_type().is_file() && m.len() <= 1024 * 1024)
    {
        return Err("sandbox requires a single regular .inf source file".into());
    }
    let source = source.canonicalize().map_err(|e| e.to_string())?;
    let engine = env::current_exe().map_err(|e| e.to_string())?;
    let mut command = Command::new("/usr/bin/timeout");
    command.args([
        "--kill-after=2s",
        "15s",
        "/usr/bin/prlimit",
        "--as=536870912",
        "--cpu=10",
        "--nproc=32",
        "--nofile=64",
        "--fsize=1048576",
        "--core=0",
        "--",
        "/usr/bin/bwrap",
        "--unshare-all",
        "--die-with-parent",
        "--new-session",
        "--cap-drop",
        "ALL",
        "--clearenv",
        "--ro-bind",
        "/usr",
        "/usr",
    ]);
    for path in ["/bin", "/lib", "/lib64", "/sbin"] {
        if Path::new(path).exists() {
            command.args(["--ro-bind", path, path]);
        }
    }
    let status = command
        .arg("--ro-bind")
        .arg(engine)
        .arg("/inf")
        .arg("--ro-bind")
        .arg(source)
        .arg("/program.inf")
        .args([
            "--proc",
            "/proc",
            "--dev",
            "/dev",
            "--tmpfs",
            "/tmp",
            "--chdir",
            "/tmp",
            "--",
            "/inf",
            "run-opt",
            "/program.inf",
        ])
        .status()
        .map_err(|e| {
            format!("sandbox unavailable (requires timeout, prlimit and bubblewrap): {e}")
        })?;
    if !status.success() {
        return Err(format!(
            "sandbox failed or exceeded resource limits ({status}); no unsandboxed fallback"
        ));
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub fn run(_: &Path) -> Result<(), String> {
    Err("sandbox is supported only on Linux with bubblewrap; no unsandboxed fallback".into())
}
