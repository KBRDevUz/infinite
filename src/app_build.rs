//! Host-specific small application bundles. The VM is implemented in Rust
//! today but the default bundle does not invoke rustc or require it at launch.
use crate::{
    native,
    project::{self, Project},
    web_build,
};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::Command,
};

const MAX_BYTES: usize = 16_000_000;
const MAX_FILES: usize = 1024;
const LIMIT: &str = "application source and UI exceed 16 MB; use Rust for large applications";
const HEADER: &str = "INFINITE-APP 1";
const RESULT: &str = "infinite-result.html";
const STYLE: &str = "body{margin:0;background:var(--ui-bg);color:var(--ui-text);font:16px var(--ui-font)}main{max-width:880px;margin:48px auto;padding:0 24px}h1{font-size:28px;font-weight:600}p{color:var(--ui-muted)}iframe{width:100%;min-height:55vh;border:1px solid var(--ui-line)}pre{white-space:pre-wrap;overflow-wrap:anywhere;font:14px var(--ui-mono)}";
const SHELL: &str = "#!/bin/sh\nset -eu\nROOT=$(CDPATH= cd -- \"$(dirname -- \"$0\")\" && pwd)\nexec \"$ROOT/runtime/inf\" app-run \"$ROOT\" \"$@\"\n";
const CMD: &str =
    "@echo off\r\n\"%~dp0runtime\\inf.exe\" app-run \"%~dp0.\" %*\r\nexit /b %errorlevel%\r\n";

type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Auto,
    Infinite,
    Rust,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ui {
    Auto,
    Monochrome,
    Native,
    None,
}

fn executable() -> &'static str {
    if cfg!(windows) {
        "inf.exe"
    } else {
        "inf"
    }
}
fn native_file() -> &'static str {
    if cfg!(windows) {
        "program.exe"
    } else {
        "program"
    }
}

fn file(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().ok_or("invalid output path")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .and_then(|mut f| f.write_all(bytes))
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn count(total: &mut usize, bytes: usize) -> Result<()> {
    *total = total.checked_add(bytes).ok_or(LIMIT)?;
    if *total > MAX_BYTES {
        return Err(LIMIT.into());
    }
    Ok(())
}

fn collect_ui(
    root: &Path,
    relative: &Path,
    depth: usize,
    total: &mut usize,
    assets: &mut Vec<(PathBuf, Vec<u8>)>,
) -> Result<()> {
    if depth > 12 {
        return Err("UI directory depth limit exceeded; use Rust for complex applications".into());
    }
    for entry in fs::read_dir(root.join(relative)).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        let name = name.to_str().ok_or("UI filenames must be portable UTF-8")?;
        if !project::portable_path(name) {
            return Err("invalid UI filename".into());
        }
        let path = relative.join(name);
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_dir() {
            collect_ui(root, &path, depth + 1, total, assets)?;
        } else if kind.is_file() {
            if assets.len() >= MAX_FILES {
                return Err("UI file limit exceeded; use Rust for large applications".into());
            }
            if path == Path::new(RESULT) {
                return Err("UI filename infinite-result.html is reserved".into());
            }
            let extension = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if path != Path::new("native.conf")
                && !matches!(
                    extension.as_str(),
                    "html"
                        | "css"
                        | "js"
                        | "json"
                        | "txt"
                        | "png"
                        | "jpg"
                        | "jpeg"
                        | "webp"
                        | "gif"
                        | "svg"
                        | "ico"
                        | "woff"
                        | "woff2"
                )
            {
                return Err(format!(
                    "unsupported UI asset {}; use Rust for native/game projects",
                    path.display()
                ));
            }
            let mut bytes = Vec::new();
            File::open(entry.path())
                .and_then(|f| {
                    f.take((MAX_BYTES - *total + 1) as u64)
                        .read_to_end(&mut bytes)
                })
                .map_err(|e| e.to_string())?;
            count(total, bytes.len())?;
            assets.push((path, bytes));
        } else {
            return Err("UI symlinks and special files are not supported".into());
        }
    }
    Ok(())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn result_page(output: &str) -> String {
    format!("<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>INFINITE output</title><style>{}{STYLE}</style><main><pre>{}</pre></main></html>", include_str!("../uilibs/infinite.css"), escape(output))
}

const DEFAULT_UI: &str = "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>INFINITE</title><link rel=\"stylesheet\" href=\"infinite.css\"><main><h1>INFINITE</h1><p>Application output</p><iframe title=\"Program output\" src=\"infinite-result.html\" sandbox></iframe></main></html>";

/// Build a launchable directory. No guest source is executed at build time.
pub fn build(input: &Path, output: &Path, engine: Engine, ui: Ui, kind: &str) -> Result<String> {
    let mut progress = crate::console::BuildStages::new(4);
    if kind != "app" {
        return Err(
            "INFINITE small-app build does not support games or large applications; use Rust"
                .into(),
        );
    }
    if output.exists() || fs::symlink_metadata(output).is_ok() {
        return Err("output already exists".into());
    }
    let project = input.is_dir() || input.file_name().and_then(|s| s.to_str()) == Some("inf.toml");
    let mut total = 0;
    let mut files = Vec::new();
    let base;
    let mut embedded = None;
    let mut standalone = None;
    if project {
        let loaded = Project::load(input).map_err(|e| format!("{e}; INFINITE requires a checked small .infy project (use Rust for native/large applications)"))?;
        base = loaded.root().to_path_buf();
        for (path, text) in loaded.snapshot() {
            count(&mut total, text.len())?;
            files.push((Path::new("project").join(path), text.as_bytes().to_vec()));
        }
    } else {
        if !crate::source::is_source(input) {
            return Err(
                "INFINITE requires .infy or .infinite source; use Rust for native/large applications".into(),
            );
        }
        let source = web_build::read_bounded(input)?;
        let module = crate::ir::compile(&source).map_err(|e| e.to_string())?;
        count(&mut total, source.len())?;
        if matches!(ui, Ui::Auto | Ui::Native) {
            embedded = crate::ui_infer::embedded(&source)?;
            standalone = Some(module);
        }
        files.push((PathBuf::from("source.infy"), source.into_bytes()));
        base = input
            .canonicalize()
            .map_err(|e| e.to_string())?
            .parent()
            .ok_or("invalid input")?
            .to_path_buf();
    }
    let mut assets = Vec::new();
    let native_path = base.join("ui/native.conf");
    let native = ui == Ui::Native
        || (ui == Ui::Auto
            && (embedded.is_some() || fs::symlink_metadata(&native_path).is_ok())
            && !base.join("ui/index.html").exists());
    let native_config = if native {
        let config = match fs::symlink_metadata(&native_path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => match embedded {
                Some(config) => config,
                None => {
                    let module = standalone.as_ref().ok_or("project needs ui/native.conf")?;
                    crate::ui_infer::infer(module, None)?
                }
            },
            Ok(info)
                if info.is_file()
                    && fs::symlink_metadata(base.join("ui")).is_ok_and(|m| m.is_dir()) =>
            {
                web_build::read_bounded(&native_path)?
            }
            _ => return Err("native UI requires a regular native.conf".into()),
        };
        count(&mut total, config.len())?;
        crate::ui_config::parse(&config)?;
        Some(config)
    } else {
        None
    };
    let engine = if engine == Engine::Auto {
        Engine::Infinite
    } else {
        engine
    };
    let custom = !native && ui == Ui::Auto && base.join("ui").exists();
    if custom {
        let root = base.join("ui");
        if !fs::symlink_metadata(&root)
            .map_err(|e| e.to_string())?
            .file_type()
            .is_dir()
        {
            return Err("UI must be a real directory".into());
        }
        collect_ui(&root, Path::new(""), 0, &mut total, &mut assets)?;
        if !assets.iter().any(|(p, _)| p == Path::new("index.html")) {
            return Err("existing UI needs ui/index.html".into());
        }
    }
    if engine == Engine::Rust {
        native::compiler()?;
    }
    progress.done("Source, configuration and assets checked");
    fs::create_dir(output).map_err(|e| format!("create app directory: {e}"))?;
    let result = (|| -> Result<String> {
        for (path, bytes) in files {
            file(&output.join(path), &bytes)?;
        }
        // Validate exactly the snapshot that will be executed.
        if project {
            Project::load(&output.join("project"))?.ir()?;
        }
        progress.done("Source snapshot staged and validated");
        if !native {
            let runtime = output.join("runtime").join(executable());
            fs::create_dir(output.join("runtime")).map_err(|e| e.to_string())?;
            fs::copy(
                std::env::current_exe().map_err(|e| e.to_string())?,
                &runtime,
            )
            .map_err(|e| e.to_string())?;
        }
        if native || engine == Engine::Rust {
            let target = output.join(native_file());
            if let Some(config) = &native_config {
                let module = if project {
                    Project::load(&output.join("project"))?.ir()?
                } else {
                    // Reuse the checked snapshot, including its resolved imports.
                    standalone.take().ok_or("missing standalone UI module")?
                };
                let cfg = crate::ui_config::parse(config)?;
                let module =
                    crate::optimizer::for_app(module, Some(&cfg)).map_err(|e| e.to_string())?;
                if engine == Engine::Rust {
                    native::build_ui(&module, config, &target)?;
                } else {
                    crate::app_image::build(&module, config, &target)?;
                }
                file(&output.join("ui/native.conf"), config.as_bytes())?;
            } else if project {
                Project::load(&output.join("project"))?.build(&target)?;
            } else {
                native::build(
                    &web_build::read_bounded(&output.join("source.infy"))?,
                    &target,
                )?;
            }
        }
        progress.done("Application runtime and executable prepared");
        let engine_name = if engine == Engine::Rust {
            "rust"
        } else {
            "infinite"
        };
        let ui_name = if ui == Ui::None {
            "none"
        } else if native {
            "native"
        } else if custom {
            "custom"
        } else {
            "monochrome"
        };
        let entry = if project { "project" } else { "source" };
        file(
            &output.join("app.conf"),
            format!("{HEADER}\n{engine_name}\n{ui_name}\n{entry}\n").as_bytes(),
        )?;
        if ui != Ui::None && !native {
            for (path, bytes) in assets {
                file(&output.join("ui").join(path), &bytes)?;
            }
            if !custom {
                file(&output.join("ui/index.html"), DEFAULT_UI.as_bytes())?;
                file(
                    &output.join("ui/infinite.css"),
                    include_str!("../uilibs/infinite.css").as_bytes(),
                )?;
            }
            file(
                &output.join("ui").join(RESULT),
                result_page("Launch the application to see output.").as_bytes(),
            )?;
        }
        if cfg!(windows) {
            let launcher = if native {
                "@echo off\r\nif \"%~1\"==\"--no-open\" (\r\n  \"%~dp0program.exe\" --describe\r\n) else (\r\n  \"%~dp0program.exe\" %*\r\n)\r\nexit /b %errorlevel%\r\n"
            } else {
                CMD
            };
            file(&output.join("run.cmd"), launcher.as_bytes())?;
        } else {
            let launcher = output.join("run.sh");
            let script = if native {
                "#!/bin/sh\nset -eu\nROOT=$(CDPATH= cd -- \"$(dirname -- \"$0\")\" && pwd)\nif [ \"${1:-}\" = --no-open ]; then exec \"$ROOT/program\" --describe; fi\nexec \"$ROOT/program\" \"$@\"\n"
            } else {
                SHELL
            };
            file(&launcher, script.as_bytes())?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(launcher, fs::Permissions::from_mode(0o755))
                    .map_err(|e| e.to_string())?;
            }
        }
        progress.done("Bundle completed");
        Ok(format!(
            "Built {engine_name} application ({ui_name} UI): {}\n",
            output.display()
        ))
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(output);
    }
    result
}

/// Build a single file. Existing HTML applications remain directory bundles;
/// a native manifest is compiled into a self-contained desktop image.
pub fn build_executable(
    input: &Path,
    output: &Path,
    engine: Engine,
    ui: Ui,
    kind: &str,
) -> Result<String> {
    let mut progress = crate::console::BuildStages::new(3);
    if kind != "app" {
        return Err(
            "only bounded small applications are supported; use Rust for large/game engines".into(),
        );
    }
    if fs::symlink_metadata(output).is_ok() {
        return Err("output already exists".into());
    }
    let project = input.is_dir() || input.file_name().and_then(|s| s.to_str()) == Some("inf.toml");
    let mut total = 0;
    let mut embedded = None;
    let (module, base) = if project {
        let loaded = Project::load(input)?;
        for (_, source) in loaded.snapshot() {
            count(&mut total, source.len())?;
        }
        (loaded.ir()?, loaded.root().to_path_buf())
    } else {
        if !crate::source::is_source(input) {
            return Err("expected .infy or .infinite source".into());
        }
        let source = web_build::read_bounded(input)?;
        if matches!(ui, Ui::Auto | Ui::Native) {
            embedded = crate::ui_infer::embedded(&source)?;
        }
        count(&mut total, source.len())?;
        let base = input
            .canonicalize()
            .map_err(|e| e.to_string())?
            .parent()
            .ok_or("invalid source path")?
            .to_path_buf();
        (
            crate::ir::compile(&source).map_err(|e| e.to_string())?,
            base,
        )
    };
    progress.done("Source compiled and verified");
    let native_path = base.join("ui/native.conf");
    let native = ui == Ui::Native
        || (ui == Ui::Auto
            && (embedded.is_some() || fs::symlink_metadata(&native_path).is_ok())
            && !base.join("ui/index.html").exists());
    if native {
        let config = match fs::symlink_metadata(&native_path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => match embedded {
                Some(config) => config,
                None => crate::ui_infer::infer(&module, None)?,
            },
            Ok(info)
                if info.is_file()
                    && fs::symlink_metadata(base.join("ui")).is_ok_and(|m| m.is_dir()) =>
            {
                web_build::read_bounded(&native_path)?
            }
            _ => {
                return Err("native UI requires a real ui directory and regular native.conf".into())
            }
        };
        count(&mut total, config.len())?;
        let settings = crate::ui_config::parse(&config)?;
        let module =
            crate::optimizer::for_app(module, Some(&settings)).map_err(|e| e.to_string())?;
        progress.done("Native UI configuration loaded");
        if engine == Engine::Rust {
            native::build_ui(&module, &config, output)?;
        } else {
            crate::app_image::build(&module, &config, output)?;
        }
        progress.done("Standalone executable written and checked");
        return Ok(format!(
            "Built {} standalone native UI: {}\n",
            if engine == Engine::Rust {
                "Rust AOT"
            } else {
                "INFINITE (no rustc)"
            },
            output.display()
        ));
    }
    if ui == Ui::Monochrome || (ui == Ui::Auto && base.join("ui/index.html").exists()) {
        return Err("HTML/monochrome web UI needs an .infapp directory; use --ui native with ui/native.conf for standalone GUI or --ui none for console".into());
    }
    let module = crate::optimizer::for_app(module, None).map_err(|e| e.to_string())?;
    progress.done("Console backend selected");
    if engine == Engine::Rust {
        native::build_module(&module, output)?;
    } else {
        let (optimized, _) = crate::optimizer::optimize(&module).map_err(|e| e.to_string())?;
        crate::native_image::build(&optimized, output)?;
    }
    progress.done("Standalone executable written");
    Ok(format!(
        "Built {} executable: {}\n",
        if engine == Engine::Rust {
            "Rust AOT"
        } else {
            "INFINITE (no rustc)"
        },
        output.display()
    ))
}

/// Execute a trusted local application bundle. Browser UI is a local result
/// page, not a native widget toolkit or general JavaScript-to-VM bridge.
pub fn run(root: &Path, no_open: bool) -> Result<String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let config = web_build::read_bounded(&root.join("app.conf"))?;
    let lines: Vec<_> = config.lines().collect();
    let [HEADER, engine @ ("infinite" | "rust"), ui @ ("monochrome" | "custom" | "native" | "none"), entry @ ("project" | "source")] =
        lines.as_slice()
    else {
        return Err("invalid INFINITE app manifest".into());
    };
    if *ui == "native" {
        let mut command = Command::new(root.join(native_file()));
        if no_open {
            command.arg("--describe");
        }
        let result = command.output().map_err(|e| e.to_string())?;
        if !result.status.success() {
            return Err(String::from_utf8_lossy(&result.stderr).into_owned());
        }
        return String::from_utf8(result.stdout).map_err(|_| "invalid native output".into());
    }
    let output = if *engine == "rust" {
        let process = Command::new(root.join(native_file()))
            .output()
            .map_err(|e| e.to_string())?;
        if !process.status.success() {
            return Err(String::from_utf8_lossy(&process.stderr).into_owned());
        }
        String::from_utf8(process.stdout).map_err(|_| "invalid native output")?
    } else if *entry == "project" {
        Project::load(&root.join("project"))?.run_vm(true)?
    } else {
        crate::run_optimized(&web_build::read_bounded(&root.join("source.infy"))?)
            .map_err(|e| e.to_string())?
    };
    if *ui != "none" {
        let folder = root.join("ui");
        if !fs::symlink_metadata(&folder)
            .map_err(|e| e.to_string())?
            .file_type()
            .is_dir()
        {
            return Err("invalid app UI directory".into());
        }
        let dest = folder.join(RESULT);
        if !fs::symlink_metadata(&dest)
            .map_err(|e| e.to_string())?
            .file_type()
            .is_file()
        {
            return Err("invalid result page".into());
        }
        let temp = folder.join(format!(".result-{}.tmp", std::process::id()));
        file(&temp, result_page(&output).as_bytes())?;
        if let Err(e) = fs::rename(&temp, &dest) {
            let _ = fs::remove_file(temp);
            return Err(e.to_string());
        }
        if !no_open {
            let opener = if cfg!(windows) {
                "explorer.exe"
            } else if cfg!(target_os = "macos") {
                "open"
            } else {
                "xdg-open"
            };
            Command::new(opener)
                .arg(folder.join("index.html"))
                .spawn()
                .map_err(|e| format!("Open ui/index.html manually: {e}"))?;
        }
    }
    Ok(output)
}
