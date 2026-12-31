//! Static UI packaging for locally trusted .infy or HTML projects.
//! No web server, network access, automatic dependency installation, or shell.
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
};

const MAX_ASSET: usize = 1_048_576;
type BuildResult<T> = Result<T, String>;

pub fn read_bounded(path: &Path) -> BuildResult<String> {
    if !path.is_file() {
        return Err(format!("not a regular file: {}", path.display()));
    }
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !file.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("not a regular file".into());
    }
    let mut bytes = Vec::new();
    file.take((MAX_ASSET + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() > MAX_ASSET {
        return Err(format!("file size limit exceeded: {}", path.display()));
    }
    String::from_utf8(bytes).map_err(|_| format!("not UTF-8: {}", path.display()))
}

fn extension(path: &Path) -> Option<&str> {
    path.extension().and_then(|s| s.to_str())
}

fn compile_scss(path: &Path, sass: &Path) -> BuildResult<String> {
    // Verify the local source is bounded, then delegate to an explicitly
    // selected, trusted Sass executable. No shell or package downloader.
    read_bounded(path)?;
    let absolute = path.canonicalize().map_err(|e| e.to_string())?;
    let mut child = Command::new(sass)
        .arg("--no-source-map")
        .arg("--style=expanded")
        .arg(absolute)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("cannot start chosen Sass compiler: {e}"))?;
    let mut bytes = Vec::new();
    let read = child
        .stdout
        .take()
        .expect("piped stdout")
        .take((MAX_ASSET + 1) as u64)
        .read_to_end(&mut bytes);
    if read.is_err() || bytes.len() > MAX_ASSET {
        let _ = child.kill();
        let _ = child.wait();
        return Err("Sass output read or size limit exceeded".into());
    }
    if !child.wait().map_err(|e| e.to_string())?.success() {
        return Err("Sass compilation failed".into());
    }
    String::from_utf8(bytes).map_err(|_| "Sass output must be UTF-8".into())
}

pub fn stylesheet(path: &Path, sass: Option<&Path>) -> BuildResult<String> {
    match extension(path) {
        Some("css") => read_bounded(path),
        Some("scss") => compile_scss(
            path,
            sass.ok_or("SCSS requires --sass pointing to an installed Sass compiler")?,
        ),
        _ => Err("stylesheet must use .css or .scss".into()),
    }
}

fn publish(path: &Path, assets: &[(&str, &str)]) -> BuildResult<()> {
    // Refuse existing directories and symlinks; never overwrite files. The
    // output parent must be a trusted local directory, not an adversarial
    // concurrently writable directory.
    fs::create_dir(path).map_err(|e| format!("cannot create new output directory: {e}"))?;
    let mut created = Vec::new();
    let result = (|| {
        for &(name, content) in assets {
            let destination = path.join(name);
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&destination)
                .map_err(|e| e.to_string())?;
            created.push(destination);
            file.write_all(content.as_bytes())
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    })();
    if result.is_err() {
        for file in created {
            let _ = fs::remove_file(file);
        }
        let _ = fs::remove_dir(path);
    }
    result
}

/// Build a static distributable web UI. HTML and JavaScript are explicitly
/// trusted local project code, not sanitized third-party content.
pub fn build(
    entry: &Path,
    style: &Path,
    script: Option<&Path>,
    sass: Option<&Path>,
    output: &Path,
) -> BuildResult<()> {
    if output.exists() {
        return Err("web output already exists; choose a new directory".into());
    }
    if !crate::source::is_source(entry) && extension(entry) != Some("html") {
        return Err("web entry must use .infy, .infinite or .html".into());
    }
    let source = read_bounded(entry)?;
    let html = if crate::source::is_source(entry) {
        crate::run_optimized(&source).map_err(|e| e.to_string())?
    } else {
        source
    };
    if html.len() > MAX_ASSET
        || !html
            .trim_start()
            .to_ascii_lowercase()
            .starts_with("<!doctype html>")
    {
        return Err("web entry must produce a bounded complete HTML document".into());
    }
    let css = stylesheet(style, sass)?;
    let js = match script {
        Some(path) if extension(path) == Some("js") => Some(read_bounded(path)?),
        Some(_) => return Err("script must use .js".into()),
        None => None,
    };
    let mut assets = vec![("index.html", html.as_str()), ("app.css", css.as_str())];
    if let Some(js) = &js {
        assets.push(("app.js", js.as_str()));
    }
    publish(output, &assets)
}
