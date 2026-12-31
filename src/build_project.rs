//! One checked project snapshot, explicit backend/profile, immutable artifact and receipt.
use crate::{digest::sha256, direct, ir, native_image, optimizer, project::Project};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const MAX_ARTIFACT: u64 = 256 * 1024 * 1024;
fn target_name(target: direct::Target) -> &'static str {
    match target {
        direct::Target::LinuxX64 => "linux-x86_64",
        direct::Target::WindowsX64 => "windows-x86_64",
        direct::Target::MacArm64 => "macos-aarch64",
    }
}
fn output_hash(path: &Path) -> Result<String, String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !meta.file_type().is_file() || meta.len() > MAX_ARTIFACT {
        return Err("invalid build artifact".into());
    }
    Ok(sha256(&fs::read(path).map_err(|e| e.to_string())?))
}
fn fingerprint(project: &Project) -> String {
    let mut files: Vec<_> = project.snapshot().collect();
    files.sort_by(|a, b| a.0.cmp(b.0));
    let mut bytes = Vec::new();
    for (path, text) in files {
        let name = path.to_string_lossy().replace('\\', "/");
        bytes.extend_from_slice(&(name.len() as u64).to_le_bytes());
        bytes.extend_from_slice(name.as_bytes());
        bytes.extend_from_slice(&(text.len() as u64).to_le_bytes());
        bytes.extend_from_slice(text.as_bytes());
    }
    sha256(&bytes)
}
fn fresh(path: &Path, text: &str) -> Result<(), String> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    if let Err(error) = file
        .write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
    {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(error.to_string());
    }
    Ok(())
}
fn create_output(path: &Path) -> Result<(), String> {
    if path.file_name().is_none() || fs::symlink_metadata(path).is_ok() {
        return Err("build destination already exists or invalid".into());
    }
    fs::create_dir(path).map_err(|e| e.to_string())
}
pub fn command(args: &[String]) -> Result<String, String> {
    let (project_path, options)=args.split_first().ok_or("usage: inf build-project PROJECT -o NEW-DIRECTORY [--profile debug|release] [--backend native|direct|rust] [--target TARGET]")?;
    let mut output = None;
    let mut profile = None;
    let mut backend = None;
    let mut requested = None;
    let (pairs, remainder) = options.as_chunks::<2>();
    if !remainder.is_empty() {
        return Err("missing build option value".into());
    }
    for pair in pairs {
        match pair[0].as_str() {
            "-o" if output.is_none() => output = Some(PathBuf::from(&pair[1])),
            "--profile" if profile.is_none() && matches!(pair[1].as_str(), "debug" | "release") => {
                profile = Some(pair[1].as_str())
            }
            "--backend"
                if backend.is_none()
                    && matches!(pair[1].as_str(), "native" | "direct" | "rust") =>
            {
                backend = Some(pair[1].as_str())
            }
            "--target" if requested.is_none() => requested = Some(direct::Target::parse(&pair[1])?),
            _ => return Err("unknown, invalid or duplicate build option".into()),
        }
    }
    let output = output.ok_or("build-project requires -o NEW-DIRECTORY")?;
    let mut stages = crate::console::BuildStages::new(4);
    let project = Project::load(Path::new(project_path))?;
    if project.manifest.library {
        return Err("build-project requires a bin manifest".into());
    }
    let backend = backend.unwrap_or("native");
    let profile = profile.unwrap_or("release");
    let host = direct::Target::host()?;
    let target = requested.unwrap_or(host);
    if backend != "direct" && target != host {
        return Err("only the direct backend accepts another supported target".into());
    }
    stages.done("Project loaded and validated");
    let raw = project.ir()?;
    let (module, before, after) = prepare(raw, profile)?;
    let source_hash = fingerprint(&project);
    stages.done("IR verified and prepared");
    let suffix = if target_name(target) == "windows-x86_64" {
        ".exe"
    } else {
        ""
    };
    let file_name = format!("{}{}", project.manifest.name, suffix);
    create_output(&output)?;
    let artifact = output.join(&file_name);
    let receipt = output.join("BUILD-RECEIPT.txt");

    let result = (|| {
        match backend {
            "direct" => direct::build_target(&module, &artifact, target)?,
            "native" => native_image::build(&module, &artifact)?,
            "rust" => crate::native::build_module(&module, &artifact)?,
            _ => unreachable!(),
        }
        stages.done("Executable emitted");
        let digest = output_hash(&artifact)?;
        let text=format!("INFINITE-BUILD 1\ntoolchain={}\nproject={}\nversion={}\nprofile={}\nbackend={}\ntarget={}\nsource_sha256={}\nartifact={}\nartifact_sha256={}\nir_before={}\nir_after={}\n",env!("CARGO_PKG_VERSION"),project.manifest.name,project.manifest.version,profile,backend,target_name(target),source_hash,file_name,digest,before,after);
        fresh(&receipt, &text)?;
        stages.done("Artifact checksum and build receipt committed");
        Ok(format!(
            "Built {}\nSHA-256: {digest}\nReceipt: {}\n",
            artifact.display(),
            receipt.display()
        ))
    })();
    if result.is_err() {
        // Only files created in the new output directory; never recursively delete.
        let _ = fs::remove_file(&artifact);
        let _ = fs::remove_file(&receipt);
        let _ = fs::remove_dir(&output);
    }
    result
}
fn prepare(raw: ir::Module, profile: &str) -> Result<(ir::Module, usize, usize), String> {
    raw.verify().map_err(|e| e.to_string())?;
    let before = raw.functions.iter().map(|f| f.code.len()).sum();
    if profile == "debug" {
        return Ok((raw, before, before));
    }
    let (module, stats) = optimizer::optimize(&raw).map_err(|e| e.to_string())?;
    Ok((module, before, stats.instructions_after))
}
pub fn verify(path: &Path) -> Result<String, String> {
    let receipt = path.join("BUILD-RECEIPT.txt");
    let meta = fs::symlink_metadata(&receipt).map_err(|e| e.to_string())?;
    if !meta.file_type().is_file() || meta.len() > 8192 {
        return Err("invalid build receipt".into());
    }
    let text = fs::read_to_string(receipt).map_err(|e| e.to_string())?;
    let mut lines = text.lines();
    if lines.next() != Some("INFINITE-BUILD 1") {
        return Err("unknown build receipt version".into());
    }
    let mut fields = std::collections::BTreeMap::new();
    for line in lines {
        let (k, v) = line.split_once('=').ok_or("invalid receipt field")?;
        if fields.insert(k, v).is_some() {
            return Err("duplicate receipt field".into());
        }
    }
    let artifact = fields.get("artifact").ok_or("missing artifact")?;
    if artifact.is_empty()
        || !artifact
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        || matches!(*artifact, "." | "..")
    {
        return Err("unsafe receipt artifact path".into());
    }
    let expected = fields.get("artifact_sha256").ok_or("missing digest")?;
    let actual = output_hash(&path.join(artifact))?;
    if actual != *expected {
        return Err("artifact hash mismatch".into());
    }
    Ok(format!(
        "Verified build artifact {artifact}\nSHA-256: {actual}\n"
    ))
}
