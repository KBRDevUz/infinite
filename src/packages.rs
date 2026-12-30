//! Explicit, hash-pinned HTTPS installation of source-only leaf packages.
use crate::{digest::sha256, project};
use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

pub fn verify_hash(bytes: &[u8], expected: &str) -> Result<(), String> {
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("expected a 64-character SHA-256 digest".into());
    }
    if !sha256(bytes).eq_ignore_ascii_case(expected) {
        return Err("package SHA-256 mismatch; nothing installed".into());
    }
    Ok(())
}

fn download(url: &str, max: usize, expected: &str) -> Result<String, String> {
    if !url.starts_with("https://")
        || url
            .bytes()
            .any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
    {
        return Err("package download requires an HTTPS URL".into());
    }
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("expected a 64-character SHA-256 digest".into());
    }
    // No shell, curl config, redirects, protocol fallback, archive extraction,
    // or installer execution. The stream itself is bounded even if the server
    // omits its length or curl does not enforce max-filesize.
    let mut child = Command::new("curl")
        .args([
            "--disable",
            "--proto",
            "=https",
            "--globoff",
            "--fail",
            "--silent",
            "--show-error",
            "--max-time",
            "30",
            "--max-filesize",
            &max.to_string(),
            "--url",
            url,
        ])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("HTTPS package installation requires curl: {e}"))?;
    let mut bytes = Vec::new();
    let result = child
        .stdout
        .take()
        .expect("piped stdout")
        .take(max as u64 + 1)
        .read_to_end(&mut bytes);
    if result.is_err() || bytes.len() > max {
        let _ = child.kill();
        let _ = child.wait();
        return Err("package download failed or exceeded size limit".into());
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("package download failed".into());
    }
    verify_hash(&bytes, expected)?;
    String::from_utf8(bytes).map_err(|_| "package is not UTF-8".into())
}

pub fn install(
    root: &Path,
    alias: &str,
    base_url: &str,
    manifest_hash: &str,
    source_hash: &str,
) -> Result<(), String> {
    if base_url.contains(['?', '#']) {
        return Err("package base URL cannot contain a query or fragment".into());
    }
    let base = base_url.trim_end_matches('/');
    let manifest = download(&format!("{base}/inf.toml"), 64 * 1024, manifest_hash)?;
    let parsed = project::parse_manifest(&manifest)?;
    if !parsed.library || !parsed.dependencies.is_empty() {
        return Err("remote package must be a source-only leaf library".into());
    }
    let source = download(&format!("{base}/{}", parsed.entry), 1_048_576, source_hash)?;
    project::install_library(root, alias, &manifest, &source)
}

pub const BUNDLED: &[&str] = &["mathx", "statsx", "textx"];

pub fn builtin(root: &Path, name: &str) -> Result<(), String> {
    let (manifest, source) = match name {
        "mathx" => (
            include_str!("../packages/mathx/inf.toml"),
            include_str!("../packages/mathx/src/lib.inf"),
        ),
        "textx" => (
            include_str!("../packages/textx/inf.toml"),
            include_str!("../packages/textx/src/lib.inf"),
        ),
        "statsx" => (
            include_str!("../packages/statsx/inf.toml"),
            include_str!("../packages/statsx/src/lib.inf"),
        ),
        _ => return Err("unknown bundled package; use inf pkg list".into()),
    };
    project::install_library(root, name, manifest, source)
}
