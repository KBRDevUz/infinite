use infinite::project::{self, Project};
use std::{
    env,
    io::{self, BufRead, IsTerminal, Read, Write},
    path::Path,
    process::{self, Command},
};

fn project_target(path: &Path) -> bool {
    path.is_dir() || path.file_name().and_then(|x| x.to_str()) == Some("inf.toml")
}

fn read_source(path: &Path) -> Result<String, String> {
    if !infinite::source::is_source(path) {
        return Err(
            "source must have .infy or .infinite extension; .inf is no longer supported".into(),
        );
    }
    infinite::web_build::read_bounded(path)
}

fn doctor() -> String {
    let rust = match infinite::native::compiler().and_then(|compiler| {
        Command::new(compiler)
            .arg("--version")
            .output()
            .map_err(|e| e.to_string())
    }) {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).trim().to_owned()
        }
        _ => "not available (legacy Rust AOT requires host rustc; build-native and supported build-direct targets do not)".into(),
    };
    let curl = match Command::new("curl").arg("--version").output() {
        Ok(output) if output.status.success() => "available",
        _ => "missing (required for remote packages and release downloads)",
    };
    let desktop = infinite::native_ui::availability();
    format!("INFINITE {}\nHost: {} {}\nInterpreter: available\nIR VM: available\nOptimizer: available\nLegacy Rust AOT: {rust}\nRuntime-assisted native compiler: built in (host target)\nPackages: local and HTTPS hash-pinned leaf libraries\nHTTPS downloader (curl): {curl}\nNative desktop: {desktop}\n",env!("CARGO_PKG_VERSION"),env::consts::OS,env::consts::ARCH)
}

fn execute(command: &str, path: &Path) -> Result<String, String> {
    if project_target(path) {
        let p = Project::load(path)?;
        return match command {
            "run" => p.run(),
            "run-ir" => p.run_vm(false),
            "run-opt" => p.run_vm(true),
            "check" => {
                p.check()?;
                Ok("OK\n".into())
            }
            "ir" => Ok(p.ir()?.dump()),
            "ir-opt" => infinite::optimizer::optimize(&p.ir()?)
                .map(|(m, _)| m.dump())
                .map_err(|e| e.to_string()),
            "emit-rust" => p.emit(),
            _ => Err("unknown execution mode".into()),
        };
    }
    let source = read_source(path)?;
    let result = match command {
        "run" => infinite::run(&source),
        "run-ir" => infinite::run_ir(&source),
        "run-opt" => infinite::run_optimized(&source),
        "ir" => infinite::ir::compile(&source).map(|m| m.dump()),
        "ir-opt" => infinite::ir::compile(&source)
            .and_then(|m| infinite::optimizer::optimize(&m))
            .map(|(m, _)| m.dump()),
        "emit-rust" => infinite::native::compile_source(&source),
        "check" => infinite::check(&source).map(|()| "OK\n".into()),
        _ => return Err("unknown execution mode".into()),
    };
    result.map_err(|e| format!("{}:{e}", path.display()))
}

fn serve_cli(args: &[String]) -> Result<String, String> {
    use infinite::http::{self, Route, Router};
    let usage = "usage: inf serve <source.infy> <port> --route GET /path handler text [--route ...] [--token-env NAME] [--max-requests N]";
    if args.len() < 7 {
        return Err(usage.into());
    }
    let source = read_source(Path::new(&args[0]))?;
    let port = args[1].parse::<u16>().map_err(|_| "invalid port")?;
    let mut routes = Vec::new();
    let mut token = None;
    let mut limit = None;
    let mut cursor = 2;
    while cursor < args.len() {
        match args[cursor].as_str() {
            "--route" if cursor + 4 < args.len() => {
                routes.push(Route::new(
                    &args[cursor + 1],
                    &args[cursor + 2],
                    &args[cursor + 3],
                    &args[cursor + 4],
                )?);
                cursor += 5;
            }
            "--token-env" if cursor + 1 < args.len() && token.is_none() => {
                let name = &args[cursor + 1];
                if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                {
                    return Err("invalid token environment variable name".into());
                }
                token = Some(env::var(name).map_err(|_| "token environment variable is not set")?);
                cursor += 2;
            }
            "--max-requests" if cursor + 1 < args.len() && limit.is_none() => {
                let n = args[cursor + 1]
                    .parse::<usize>()
                    .map_err(|_| "invalid connection limit")?;
                if !(1..=1_000_000).contains(&n) {
                    return Err("invalid connection limit".into());
                }
                limit = Some(n);
                cursor += 2;
            }
            _ => return Err(usage.into()),
        }
    }
    let router = Router::new(&source, &routes, token.as_deref())?;
    let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port))
        .map_err(|e| e.to_string())?;
    eprintln!(
        "INFINITE local development HTTP at http://{}",
        listener.local_addr().map_err(|e| e.to_string())?
    );
    http::serve(listener, &router, limit.unwrap_or(10_000))?;
    Ok("HTTP connection limit reached\n".into())
}

fn ui_serve_cli(args: &[String]) -> Result<String, String> {
    use infinite::ui_session::{parse_type, parse_value, Event, Session};
    let usage = "usage: inf ui-serve <source.infy> <port> <state-type> <initial> <view> --token-env NAME --event ID HANDLER TYPE LABEL [--event ...] [--max-requests N] [--layout tree] [--html FILE] [--style CSS|SCSS] [--sass EXE] [--script JS]";
    if args.len() < 12 || args[5] != "--token-env" {
        return Err(usage.into());
    }
    let source = read_source(Path::new(&args[0]))?;
    let port = args[1].parse::<u16>().map_err(|_| "invalid UI port")?;
    let state = parse_value(parse_type(&args[2])?, &args[3])?;
    let view = &args[4];
    let name = &args[6];
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return Err("invalid token environment variable name".into());
    }
    let token = env::var(name).map_err(|_| "UI token environment variable is not set")?;
    let mut events = Vec::new();
    let mut cursor = 7;
    let mut limit = None;
    let mut tree = false;
    let mut assets = infinite::http::UiAssets::default();
    let mut style = None;
    let mut sass = None;
    while cursor < args.len() {
        match args[cursor].as_str() {
            "--event" if cursor + 4 < args.len() && events.len() < 64 => {
                events.push(Event {
                    id: args[cursor + 1].clone(),
                    handler: args[cursor + 2].clone(),
                    input: parse_type(&args[cursor + 3])?,
                    label: args[cursor + 4].clone(),
                });
                cursor += 5;
            }
            "--max-requests" if cursor + 1 < args.len() && limit.is_none() => {
                limit = Some(
                    args[cursor + 1]
                        .parse::<usize>()
                        .map_err(|_| "invalid UI request limit")?,
                );
                cursor += 2;
            }
            "--layout" if cursor + 1 < args.len() && args[cursor + 1] == "tree" && !tree => {
                tree = true;
                cursor += 2;
            }
            "--html" if cursor + 1 < args.len() && assets.html.is_none() => {
                assets.html = Some(infinite::web_build::read_bounded(Path::new(
                    &args[cursor + 1],
                ))?);
                cursor += 2;
            }
            "--style" if cursor + 1 < args.len() && style.is_none() => {
                style = Some(Path::new(&args[cursor + 1]));
                cursor += 2;
            }
            "--sass" if cursor + 1 < args.len() && sass.is_none() => {
                sass = Some(Path::new(&args[cursor + 1]));
                cursor += 2;
            }
            "--script" if cursor + 1 < args.len() && assets.script.is_none() => {
                assets.script = Some(infinite::web_build::read_bounded(Path::new(
                    &args[cursor + 1],
                ))?);
                cursor += 2;
            }
            _ => return Err(usage.into()),
        }
    }
    if let Some(path) = style {
        assets.style = Some(infinite::web_build::stylesheet(path, sass)?);
    } else if sass.is_some() {
        return Err("--sass requires --style".into());
    }
    let mut session = Session::with_layout(&source, state, view, events, tree)?;
    let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port))
        .map_err(|e| e.to_string())?;
    eprintln!(
        "INFINITE UI at http://{}",
        listener.local_addr().map_err(|e| e.to_string())?
    );
    infinite::http::serve_ui_assets(
        listener,
        &mut session,
        &token,
        limit.unwrap_or(10_000),
        &assets,
    )?;
    Ok("UI connection limit reached\n".into())
}

fn ui_native_cli(args: &[String]) -> Result<String, String> {
    use infinite::ui_session::{parse_type, parse_value, Event, Session};
    let usage = "usage: inf ui-native <source.infy> <state-type> <initial> <view> --event ID HANDLER TYPE LABEL [--event ...] [--width N] [--describe|--smoke]";
    if args.len() < 9 {
        return Err(usage.into());
    }
    let source = read_source(Path::new(&args[0]))?;
    let state = parse_value(parse_type(&args[1])?, &args[2])?;
    let mut events = Vec::new();
    let mut width = None;
    let mut describe = false;
    let mut smoke = false;
    let mut i = 4;
    while i < args.len() {
        match args[i].as_str() {
            "--event" if i + 4 < args.len() && events.len() < 64 => {
                events.push(Event {
                    id: args[i + 1].clone(),
                    handler: args[i + 2].clone(),
                    input: parse_type(&args[i + 3])?,
                    label: args[i + 4].clone(),
                });
                i += 5;
            }
            "--width" if i + 1 < args.len() && width.is_none() => {
                width = Some(
                    args[i + 1]
                        .parse::<i32>()
                        .map_err(|_| "invalid native width")?,
                );
                i += 2;
            }
            "--describe" if !describe && !smoke => {
                describe = true;
                i += 1;
            }
            "--smoke" if !describe && !smoke => {
                smoke = true;
                i += 1;
            }
            _ => return Err(usage.into()),
        }
    }
    let width = width.unwrap_or(640);
    let mut session = Session::with_layout(&source, state, &args[3], events, true)?;
    if describe {
        return Ok(infinite::native_ui::Form::from_session(&session, width, "")?.describe());
    }
    infinite::native_ui::run(&mut session, width, smoke)?;
    Ok(if smoke {
        "Native widget smoke passed\n".into()
    } else {
        "Native window closed\n".into()
    })
}

fn ui_window_cli(args: &[String]) -> Result<String, String> {
    let usage = "usage: inf ui-window <port> --mode tk|webview --python PATH --token-env NAME";
    if args.len() != 7 || args[1] != "--mode" || args[3] != "--python" || args[5] != "--token-env" {
        return Err(usage.into());
    }
    let port = args[0].parse::<u16>().map_err(|_| "invalid UI port")?;
    if port == 0 || !matches!(args[2].as_str(), "tk" | "webview") {
        return Err(usage.into());
    }
    let token = env::var(&args[6]).map_err(|_| "UI token environment variable is not set")?;
    if !(32..=128).contains(&token.len())
        || !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err("invalid UI bearer token".into());
    }
    // Explicit trusted Python interpreter; no shell, package install or URL.
    let status = Command::new(&args[4])
        .args([
            "-I",
            "-c",
            include_str!("../assets/ui/desktop.py"),
            &args[2],
            &args[0],
        ])
        .env("INFINITE_UI_ACCESS_TOKEN", token)
        .status()
        .map_err(|e| format!("cannot launch selected desktop adapter: {e}"))?;
    if !status.success() {
        return Err(format!("desktop adapter exited with {status}"));
    }
    Ok("Desktop window closed\n".into())
}

fn package_cli(args: &[String]) -> Result<String, String> {
    match args {
        [command] if command == "list" => Ok(infinite::packages::BUNDLED.join("\n") + "\n"),
        [command, root, name] if command == "builtin" => {
            infinite::packages::builtin(Path::new(root), name)?;
            Ok(format!("Linked local package {name} and updated inf.lock\n"))
        }
        [command, root, alias, path] if command == "add" => {
            project::add_local_library(Path::new(root), alias, Path::new(path))?;
            Ok(format!("Installed {alias} and updated inf.lock\n"))
        }
        [command, root, alias, url, manifest, source] if command == "install" => {
            infinite::packages::install(Path::new(root), alias, url, manifest, source)?;
            Ok(format!("Installed verified {alias} and updated inf.lock\n"))
        }
        [command, root] if command == "installed" => project::installed_libraries(Path::new(root)),
        [command, root, alias] if command == "remove" => {
            project::remove_library(Path::new(root), alias)?;
            Ok(format!("Detached {alias}; previous package files retained\n"))
        }
        [command, root, alias, path] if command == "update-local" => {
            project::update_local_library(Path::new(root), alias, Path::new(path))?;
            Ok(format!("Updated {alias} and inf.lock\n"))
        }
        [command, root, alias, url, manifest, source] if command == "update" => {
            infinite::packages::update(Path::new(root), alias, url, manifest, source)?;
            Ok(format!("Updated verified {alias} and inf.lock\n"))
        }
        [command, index, digest] if command == "registry" => {
            Ok(infinite::packages::Registry::load(index, digest)?.list())
        }
        [command, root, alias, index, digest, name, version]
            if matches!(command.as_str(), "fetch" | "fetch-update") =>
        {
            let registry = infinite::packages::Registry::load(index, digest)?;
            registry.install(Path::new(root), alias, name, version, command == "fetch-update")?;
            Ok(format!("Installed verified {name} {version} as {alias} and updated inf.lock\n"))
        }
        _ => Err("usage: inf pkg list | installed <project> | builtin <project> <name> | add <project> <alias> <library-dir> | update-local <project> <alias> <library-dir> | remove <project> <alias> | install|update <project> <alias> <https-base-url> <manifest-sha256> <source-sha256> | registry <index> <index-sha256> | fetch|fetch-update <project> <alias> <index> <index-sha256> <name> <version>".into()),
    }
}

fn bridge(source: &str, name: &str, value: infinite::value::Value) -> Result<String, String> {
    let backend =
        infinite::backend::Backend::compile(source, &[name]).map_err(|e| e.to_string())?;
    let result = backend
        .invoke(name, vec![value])
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "{}{}\n",
        result.output,
        result.value.render(1_048_576)?
    ))
}

fn verified_module(path: &Path) -> Result<infinite::ir::Module, String> {
    if project_target(path) {
        Project::load(path)?.ir()
    } else {
        infinite::ir::compile(&read_source(path)?).map_err(|e| e.to_string())
    }
}

fn verify_cli(args: &[String]) -> Result<String, String> {
    let (path, native) = match args {
        [path] => (path, false),
        [path, flag] if flag == "--native" => (path, true),
        _ => return Err("usage: inf verify <file.infy|project> [--native]".into()),
    };
    let path = Path::new(path);
    let expected = execute("run", path)?;
    for mode in ["run-ir", "run-opt"] {
        if execute(mode, path)? != expected {
            return Err(format!("{mode} output differs from the AST interpreter"));
        }
    }
    if native {
        infinite::tooling::verify_native(&verified_module(path)?, &expected)?;
    }
    let engines = if native {
        "AST, IR, optimized IR, native"
    } else {
        "AST, IR, optimized IR"
    };
    Ok(format!(
        "Verified {engines}\nOutput bytes: {}\nSHA-256: {}\n",
        expected.len(),
        infinite::digest::sha256(expected.as_bytes())
    ))
}

fn cli(args: &[String]) -> Result<String, String> {
    match args.get(1).map(String::as_str){
        None|Some("help"|"--help")=>Ok("INFINITE experimental toolchain\nSource files: .infy (primary) or .infinite; .inf is not supported.\nUsage:\n  inf <run|run-ir|run-opt|check|ir|ir-opt|emit-rust> [file.infy|project]\n  inf build [file.infy|project] -o <output.infapp> [--engine auto|infinite|rust] [--ui auto|monochrome|native|none] [--kind app|game|large]\n  inf build [file.infy|project] -o <executable> [--engine infinite|rust] [--ui auto|native|none] (default: no rustc)\n  inf build-project PROJECT -o NEW-DIRECTORY [--profile debug|release] [--backend native|direct|rust] [--target TARGET]\n  inf verify-build BUILD-DIRECTORY\n  inf app-run <app-directory> [--no-open]\n  inf build-native <file.infy|project> -o <host-executable> (all concrete types; no rustc)\n  inf build-direct <file.infy|project> -o <executable> [--target linux-x86_64|windows-x86_64|macos-aarch64]\n  inf emit-direct-object <file.infy|project> -o <file.o> [--target macos-aarch64]\n  inf ui-serve <source.infy> <port> <state-type> <initial> <view> --token-env NAME --event ID HANDLER TYPE LABEL [--max-requests N] [--layout tree] [--html FILE] [--style CSS|SCSS] [--sass EXE] [--script JS]\n  inf web-build <entry.infy|entry.html> <style.css|style.scss> -o <directory> [--script app.js] [--sass executable]\n  inf serve <source.infy> <port> --route GET /path handler text [--route ...] [--token-env NAME] [--max-requests N]\n  inf ui-config <file.infinite|project> [--state VALUE]\n  inf emit-ui-rust <file.infy|project> <native.conf>\n  inf ui-native <source.infy> <state-type> <initial> <view> --event ID HANDLER TYPE LABEL [--width N] [--describe|--smoke]\n  inf ui-window <port> --mode tk|webview --python PATH --token-env NAME\n  inf new <directory>\n  inf lock [project]\n  inf source-map [project]\n  inf check-native [file.infy|project]\n  inf sandbox <file.infy> (Linux)\n  inf lib list | deps FILE | sync FILE | install NAME | verify NAME | update NAME [VERSION INDEX_SHA256]\n  inf pkg list | installed <project> | builtin <project> <name> | add <project> <alias> <library-dir> | update-local <project> <alias> <library-dir> | remove <project> <alias> | install|update <project> <alias> <https-base-url> <manifest-sha256> <source-sha256> | registry <index> <index-sha256> | fetch|fetch-update <project> <alias> <index> <index-sha256> <name> <version>\n  inf debug <file.infy> [--machine]\n  inf check-stdin\n  inf parallel <file.infy> <export> <workers> <int>...\n  inf fs <root> <list|text|hex|stat|mkdir> <relative>\n  inf file-write <file.infy> <export> <root> <new-relative>\n  inf file-run <file.infy> <export> <root> <list|text|hex> <relative>\n  inf ffi-run <file.infy> <export> --trust-native <absolute-library> <symbol> <i64|f64> <value>\n  inf shell (process-isolated terminal; pwd, cd, exit)\n  inf verify <file.infy|project> [--native]\n  inf inspect <file.infy|project>\n  inf supervise <file.infy|project>\n  inf paths [--init]\n  inf cache status|list|verify|prune|clear --yes|import FILE SHA256\n  inf diagnostics status|list|report|show NAME|prune|clear --yes|dump --consent\n  inf update check | inf update download EXISTING-DIRECTORY [--version TAG]\n  inf menu | inf compatibility FILE-OR-PROJECT | inf doctor | inf builtins | inf version\n".into()),
        Some("menu") if args.len() == 2 => terminal_menu(),
        Some("compatibility") if args.len() == 3 => {
            verified_module(Path::new(&args[2]))?;
            Ok(format!("Compatible with current syntax and verified IR ({})\nNo automatic source migration was performed.\n", env!("CARGO_PKG_VERSION")))
        },
        Some("update") => infinite::distribution::command(&args[2..]),
        Some("build-project") => infinite::build_project::command(&args[2..]),
        Some("verify-build") if args.len()==3 => infinite::build_project::verify(Path::new(&args[2])),
        Some("paths") => infinite::tooling::paths(&args[2..]),
        Some("cache") => infinite::tooling::cache(&args[2..]),
        Some("diagnostics") => infinite::tooling::diagnostics(&args[2..]),
        Some("verify") => verify_cli(&args[2..]),
        Some("inspect") if args.len() == 3 => infinite::tooling::inspect(&verified_module(Path::new(&args[2]))?),
        Some("supervise") if args.len() == 3 => {
            let child = vec!["run-opt".to_owned(), args[2].clone()];
            let status = infinite::tooling::child(&child, false)?;
            if !status.success() {
                return Err(format!("Supervised process failed: {status}"));
            }
            Ok(String::new())
        }
        Some("build-native") if args.len() == 5 && args[3] == "-o" => {
            let path = Path::new(&args[2]);
            let module = if project_target(path) { Project::load(path)?.ir()? } else { infinite::ir::compile(&read_source(path)?).map_err(|e| e.to_string())? };
            let (module, _) = infinite::optimizer::optimize(&module).map_err(|e| e.to_string())?;
            infinite::native_image::build(&module, Path::new(&args[4]))?;
            Ok("Built host native runtime-assisted executable (no rustc)\n".into())
        }
        Some("build-direct" | "emit-direct-object") if args.len() == 5 || args.len() == 7 => {
            if args[3] != "-o" || (args.len() == 7 && args[5] != "--target") {
                return Err("usage: inf build-direct INPUT -o OUTPUT [--target linux-x86_64|windows-x86_64|macos-aarch64]".into());
            }
            let path = Path::new(&args[2]);
            let module = if project_target(path) {
                Project::load(path)?.ir()?
            } else {
                infinite::ir::compile(&read_source(path)?).map_err(|e| e.to_string())?
            };
            let (module, _) = infinite::optimizer::optimize(&module).map_err(|e| e.to_string())?;
            if args[1] == "emit-direct-object" {
                if args.len() == 7 && args[6] != "macos-aarch64" {
                    return Err("emit-direct-object supports macos-aarch64".into());
                }
                let object = infinite::direct_arm::emit_macos_object(&module)?;
                use std::io::Write;
                let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&args[4]).map_err(|e| e.to_string())?;
                file.write_all(&object).map_err(|e| e.to_string())?;
                Ok("Emitted Mach-O ARM64 machine-code object\n".into())
            } else {
                let target = if args.len() == 7 {
                    infinite::direct::Target::parse(&args[6])?
                } else {
                    infinite::direct::Target::host()?
                };
                infinite::direct::build_target(&module, Path::new(&args[4]), target)?;
                Ok(format!("Built direct executable for {target:?} (no rustc)\n"))
            }
        }
        Some("ui-serve") => ui_serve_cli(&args[2..]),
        Some("ui-window") => ui_window_cli(&args[2..]),
        Some("ui-native") => ui_native_cli(&args[2..]),
        Some("emit-ui-rust") if args.len()==4 => {
            let input=Path::new(&args[2]);
            let module=if project_target(input){Project::load(input)?.ir()?}else{infinite::ir::compile(&read_source(input)?).map_err(|e|e.to_string())?};
            let config=infinite::web_build::read_bounded(Path::new(&args[3]))?;
            infinite::native::emit_ui(&module,&config).map_err(|e|e.to_string())
        },
        Some("version"|"--version")=>Ok(format!("inf {}\n",env!("CARGO_PKG_VERSION"))),
        Some("builtins")=>Ok(infinite::stdlib::catalog()),
        Some("doctor") if args.len()==2=>Ok(doctor()),
        Some("new") if args.len()==3=>{
            project::new_project(Path::new(&args[2]))?;
            Ok(format!("Created {}\n",args[2]))
        }
        Some("lock") if args.len()<=3=>{
            project::lock(Path::new(args.get(2).map_or(".",String::as_str)))?;
            Ok("Locked local dependencies\n".into())
        }
        Some("source-map") if args.len()<=3=>Ok(Project::load(Path::new(args.get(2).map_or(".",String::as_str)))?.source_map()),
        Some("check-native") if args.len() <= 3 => {
            let path = Path::new(args.get(2).map_or(".", String::as_str));
            let rust = execute("emit-rust", path)?;
            infinite::native::check_rust(&rust)?;
            Ok("OK (INFINITE and generated Rust checked)\n".into())
        }
        Some("check-stdin") if args.len() == 2 => {
            use std::io::Read;
            let mut source = String::new();
            std::io::stdin().take(1_048_577).read_to_string(&mut source).map_err(|e| e.to_string())?;
            infinite::check(&source).map_err(|e| e.to_string())?;
            Ok("OK\n".into())
        }
        Some("debug") if args.len() == 3 || (args.len() == 4 && args[3] == "--machine") => {
            let source = read_source(Path::new(&args[2]))?;
            infinite::debugger::session(&source, &mut std::io::stdin().lock(), &mut std::io::stdout().lock(), args.len() == 4)?;
            Ok(String::new())
        }
        Some("parallel") if args.len() >= 6 => {
            use infinite::value::Value;
            let source = read_source(Path::new(&args[2]))?;
            let name = &args[3];
            let workers = args[4].parse::<usize>().map_err(|_| "invalid worker count")?;
            let tasks = args[5..].iter().map(|s| s.parse::<i64>().map(|value| vec![Value::Int(value)]).map_err(|_| "parallel CLI expects integers")).collect::<Result<Vec<_>,_>>()?;
            let backend = infinite::backend::Backend::compile(&source, &[name]).map_err(|e| e.to_string())?;
            let results = backend.invoke_parallel(name, tasks, workers).map_err(|e| e.to_string())?;
            let mut output = String::new();
            for (index, result) in results.into_iter().enumerate() {
                match result {
                    Ok(result) => {
                        use std::fmt::Write;
                        output.push_str(&result.output);
                        writeln!(output, "{index}: {}", result.value.render(1_048_576).map_err(|e| e.to_string())?).unwrap();
                    }
                    Err(error) => {
                        use std::fmt::Write;
                        writeln!(output, "{index}: error: {error}").unwrap();
                    }
                }
            }
            Ok(output)
        }
        Some("fs") if args.len() == 5 => {
            let files = infinite::host::Files::new(Path::new(&args[2]))?;
            if args[3] == "mkdir" { files.create_directory(Path::new(&args[4]))?; Ok("Directory created\n".into()) }
            else { Ok(format!("{}\n", files.read(Path::new(&args[4]), &args[3])?)) }
        }
        Some("file-write") if args.len() == 6 => {
            let source = read_source(Path::new(&args[2]))?;
            let name = &args[3];
            let backend = infinite::backend::Backend::compile(&source, &[name]).map_err(|e| e.to_string())?;
            if !backend.signature(name).is_some_and(|(params, result)| params.is_empty() && result == infinite::ast::Type::String) { return Err("file-write export must take no arguments and return string".into()); }
            let files = infinite::host::Files::new(Path::new(&args[4]))?;
            let result = backend.invoke(name, Vec::new()).map_err(|e| e.to_string())?;
            let infinite::value::Value::String(value) = result.value else { return Err("expected string export".into()); };
            files.create_text(Path::new(&args[5]), &value)?;
            Ok(format!("{}Created new file\n", result.output))
        }
        Some("file-run") if args.len() == 7 => {
            let source = read_source(Path::new(&args[2]))?;
            let files = infinite::host::Files::new(Path::new(&args[4]))?;
            let value = files.read(Path::new(&args[6]), &args[5])?;
            bridge(&source, &args[3], infinite::value::Value::String(value.into()))
        }
        Some("ffi-run") if args.len() == 9 && args[4] == "--trust-native" => {
            use infinite::value::Value;
            let source = read_source(Path::new(&args[2]))?;
            let name = &args[3];
            let backend = infinite::backend::Backend::compile(&source, &[name]).map_err(|e| e.to_string())?;
            let path = Path::new(&args[5]);
            let symbol = &args[6];
            // Explicitly trusted local native library. The user is responsible for its ABI.
            let value = match args[7].as_str() {
                "i64" if backend.signature(name).is_some_and(|(params, _)| params == [infinite::ast::Type::Int]) => {
                    Value::Int(unsafe { infinite::host_ffi::call_i64(path, symbol, args[8].parse().map_err(|_| "invalid i64")?)? })
                }
                "f64" if backend.signature(name).is_some_and(|(params, _)| params == [infinite::ast::Type::Float]) => {
                    Value::Float(unsafe { infinite::host_ffi::call_f64(path, symbol, args[8].parse().map_err(|_| "invalid f64")?)? })
                }
                _ => return Err("FFI export must accept one matching int or float argument".into()),
            };
            let result = backend.invoke(name, vec![value]).map_err(|e| e.to_string())?;
            Ok(format!("{}{}\n", result.output, result.value.render(1_048_576)?))
        }
        Some("sandbox") if args.len() == 3 => {
            infinite::sandbox::run(Path::new(&args[2]))?;
            Ok(String::new())
        }
        Some("lib") => infinite::libraries::command(&args[2..]),
        Some("pkg") => package_cli(&args[2..]),
        Some("serve") => serve_cli(&args[2..]),
        Some("web-build") => {
            if args.len() < 6 || args[4] != "-o" {
                return Err("usage: inf web-build <entry.infy|entry.html> <style.css|style.scss> -o <directory> [--script app.js] [--sass executable]".into());
            }
            let mut script = None;
            let mut sass = None;
            let (extra, remainder) = args[6..].as_chunks::<2>();
            for pair in extra {
                match pair[0].as_str() {
                    "--script" if script.is_none() => script = Some(Path::new(&pair[1])),
                    "--sass" if sass.is_none() => sass = Some(Path::new(&pair[1])),
                    _ => return Err("unexpected or duplicate web-build option".into()),
                }
            }
            if !remainder.is_empty() {
                return Err("missing web-build option value".into());
            }
            infinite::web_build::build(
                Path::new(&args[2]), Path::new(&args[3]), script, sass, Path::new(&args[5]),
            )?;
            Ok(format!("Built static web UI at {}\n",args[5]))
        }
        Some("ui-config") if args.len()==3 || (args.len()==5 && args[3]=="--state") => {
            let path = Path::new(&args[2]);
            let mut embedded = None;
            let (module,root) = if project_target(path) {
                let project=Project::load(path)?;
                (project.ir()?,project.root().to_path_buf())
            } else {
                let source = read_source(path)?;
                if args.len() == 3 {
                    embedded = infinite::ui_infer::embedded(&source)?;
                }
                (infinite::ir::compile(&source).map_err(|e|e.to_string())?,
                 path.canonicalize().map_err(|e|e.to_string())?.parent().ok_or("missing directory")?.to_path_buf())
            };
            let config = match embedded {
                Some(config) => config,
                None => infinite::ui_infer::infer(&module,args.get(4).map(String::as_str))?,
            };
            let dir=root.join("ui");
            match std::fs::create_dir(&dir) {
                Ok(()) => {}
                Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists && std::fs::symlink_metadata(&dir).is_ok_and(|m|m.is_dir()) => {}
                Err(e)=>return Err(e.to_string()),
            }
            let target=dir.join("native.conf");
            let mut out=std::fs::File::create_new(&target).map_err(|e|e.to_string())?;
            out.write_all(config.as_bytes()).map_err(|e|e.to_string())?;
            Ok(format!("Created {}\n",target.display()))
        }
        Some("build")=>{
            use infinite::app_build::{Engine, Ui};
            let (path, options) = if args.get(2).is_some_and(|s| s == "-o") {
                (Path::new("."), &args[2..])
            } else if args.len() >= 3 {
                (Path::new(&args[2]), &args[3..])
            } else { return Err("usage: inf build [file.infy|project] -o <output> [--engine auto|infinite|rust] [--ui auto|monochrome|native|none] [--kind app|game|large]".into()); };
            if options.len() < 2 || options[0] != "-o" { return Err("build requires -o <output>".into()); }
            let output = Path::new(&options[1]);
            let app = output.extension().is_some_and(|s| s == "infapp");
            let mut engine = None;
            let mut ui = None;
            let mut kind = None;
            let (pairs, remainder) = options[2..].as_chunks::<2>();
            if !remainder.is_empty() { return Err("missing build option value".into()); }
            for pair in pairs {
                match pair[0].as_str() {
                    "--engine" if engine.is_none() => engine = Some(match pair[1].as_str() { "auto"=>Engine::Auto, "infinite"=>Engine::Infinite, "rust"=>Engine::Rust, _=>return Err("unknown build engine".into()) }),
                    "--ui" if ui.is_none() => ui = Some(match pair[1].as_str() { "auto"=>Ui::Auto, "monochrome"=>Ui::Monochrome, "native"=>Ui::Native, "none"=>Ui::None, _=>return Err("unknown build UI".into()) }),
                    "--kind" if kind.is_none() => kind = Some(pair[1].as_str()),
                    _=>return Err("unknown or duplicate build option".into()),
                }
            }
            let engine=engine.unwrap_or(Engine::Auto);
            let ui=ui.unwrap_or(Ui::Auto);
            let kind=kind.unwrap_or("app");
            if app { infinite::app_build::build(path,output,engine,ui,kind) }
            else { infinite::app_build::build_executable(path,output,engine,ui,kind) }
        }
        Some("app-run") if args.len()==3 || (args.len()==4 && args[3]=="--no-open") => {
            infinite::app_build::run(Path::new(&args[2]), args.len()==4)
        }
        Some(command @ ("run"|"run-ir"|"run-opt"|"check"|"ir"|"ir-opt"|"emit-rust"))=>{
            if args.len()>3{return Err(format!("usage: inf {command} [file.infy|project]"));}
            execute(command,Path::new(args.get(2).map_or(".",String::as_str)))
        }
        Some(other)=>Err(format!("unknown command or invalid arguments '{other}'; see inf help")),
    }
}

// This is an INFINITE command prompt, not an OS command evaluator.
fn shell_words(line: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quote = None;
    let mut started = false;
    for ch in line.chars() {
        match quote {
            Some(end) if ch == end => quote = None,
            Some(_) => word.push(ch),
            None if ch == '"' || ch == '\'' => {
                quote = Some(ch);
                started = true;
            }
            None if ch.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            None => {
                word.push(ch);
                started = true;
            }
        }
    }
    if quote.is_some() {
        return Err("Unclosed quote".into());
    }
    if started {
        words.push(word);
    }
    Ok(words)
}

const MAX_SHELL_LINE: usize = 65_536;

fn shell_line(input: &mut impl BufRead) -> io::Result<Option<Vec<u8>>> {
    let mut bytes = Vec::new();
    (&mut *input)
        .take(MAX_SHELL_LINE as u64 + 1)
        .read_until(b'\n', &mut bytes)?;
    if bytes.is_empty() {
        return Ok(None);
    }
    if bytes.len() > MAX_SHELL_LINE {
        if !bytes.ends_with(b"\n") {
            input.skip_until(b'\n')?;
        }
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Shell command exceeds 64 KiB",
        ));
    }
    Ok(Some(bytes))
}

fn shell() -> Result<String, String> {
    let input = io::stdin();
    let interactive = input.is_terminal();
    println!(
        "INFINITE {} | help, pwd, cd, exit",
        env!("CARGO_PKG_VERSION")
    );
    loop {
        if interactive && infinite::console::enabled() {
            eprint!("\x1b[36minf> \x1b[0m");
            io::stderr().flush().map_err(|e| e.to_string())?;
        } else {
            print!("inf> ");
        }
        io::stdout().flush().map_err(|e| e.to_string())?;
        // Release the stdin lock before spawning a command.
        let bytes = match shell_line(&mut input.lock()) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => break,
            Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                eprintln!("error: {error}");
                continue;
            }
            Err(error) => return Err(error.to_string()),
        };
        let line = match String::from_utf8(bytes) {
            Ok(line) => line,
            Err(_) => {
                eprintln!("error: Shell commands must be UTF-8");
                continue;
            }
        };
        let words = match shell_words(&line) {
            Ok(words) => words,
            Err(error) => {
                eprintln!("error: {error}");
                continue;
            }
        };
        match words.first().map(String::as_str) {
            None => continue,
            Some("exit" | "quit") if words.len() == 1 => break,
            Some("shell" | "menu" | "check-stdin") => {
                eprintln!("Use this command outside the interactive terminal.");
            }
            Some("pwd" | "cd") if words.len() == 1 => match env::current_dir() {
                Ok(path) => println!("{}", path.display()),
                Err(error) => eprintln!("error: {error}"),
            },
            Some("cd") if words.len() == 2 => {
                if let Err(error) = env::set_current_dir(&words[1]) {
                    eprintln!("error: {error}");
                }
            }
            _ => match infinite::tooling::child(&words, interactive) {
                Ok(status) if status.success() => {}
                Ok(status) => eprintln!("Command failed ({status}); shell remains open."),
                Err(error) => eprintln!("error: {error}"),
            },
        }
    }
    Ok(String::new())
}

fn terminal_menu() -> Result<String, String> {
    let input = io::stdin();
    if !input.is_terminal() || !io::stdout().is_terminal() {
        return Err("menu requires an interactive terminal; use inf help for scripts".into());
    }
    loop {
        println!("\nINFINITE {}\n[1] Check for updates\n[2] Download a verified update\n[3] Doctor\n[4] State and cache paths\n[0] Exit", env!("CARGO_PKG_VERSION"));
        print!("> ");
        io::stdout().flush().map_err(|e| e.to_string())?;
        let Some(line) = shell_line(&mut input.lock()).map_err(|e| e.to_string())? else {
            break;
        };
        let line = String::from_utf8(line).map_err(|e| e.to_string())?;
        let result = match line.trim() {
            "1" => infinite::distribution::command(&["check".into()]),
            "2" => {
                print!("Existing download directory (empty to cancel): ");
                io::stdout().flush().map_err(|e| e.to_string())?;
                let Some(dir) = shell_line(&mut input.lock()).map_err(|e| e.to_string())? else {
                    break;
                };
                let dir = String::from_utf8(dir).map_err(|e| e.to_string())?;
                if dir.trim().is_empty() {
                    continue;
                }
                infinite::distribution::command(&["download".into(), dir.trim().into()])
            }
            "3" => Ok(doctor()),
            "4" => infinite::tooling::paths(&[]),
            "0" => break,
            _ => {
                eprintln!("Choose 0–4.");
                continue;
            }
        };
        match result {
            Ok(output) => print!("{output}"),
            Err(error) => eprintln!("error: {error}"),
        }
    }
    Ok(String::new())
}

fn main() {
    infinite::state::install_panic_hook();
    if env::args().nth(1).as_deref() == Some("__build-wait-dialog") {
        match infinite::build_watch::ask_cancel() {
            Ok(true) => process::exit(42),
            Ok(false) => process::exit(0),
            Err(error) => {
                eprintln!("error: {error}");
                process::exit(1);
            }
        }
    }
    let result = infinite::app_image::embedded()
        .or_else(infinite::native_image::embedded)
        .unwrap_or_else(|| {
            let args: Vec<String> = env::args().collect();
            if (args.len() == 2 && args[1] == "shell")
                || (args.len() == 1 && io::stdin().is_terminal() && io::stdout().is_terminal())
            {
                shell()
            } else {
                cli(&args)
            }
        });
    match result {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("error: {error}");
            process::exit(1);
        }
    }
}

#[cfg(test)]
mod terminal_tests {
    use super::{shell_line, shell_words, MAX_SHELL_LINE};

    #[test]
    fn quotes_and_windows_paths_are_preserved() {
        assert_eq!(
            shell_words(r#"run "C:\My Project\main.infy""#).unwrap(),
            ["run", r"C:\My Project\main.infy"]
        );
        assert!(shell_words("run 'unfinished").is_err());
        assert!(shell_words("   ").unwrap().is_empty());
    }
    #[test]
    fn oversized_line_is_drained_without_losing_the_next_command() {
        let mut input = vec![b'x'; MAX_SHELL_LINE + 5];
        input.extend_from_slice(b"\nversion\n");
        let mut reader = std::io::Cursor::new(input);
        assert!(shell_line(&mut reader).is_err());
        assert_eq!(shell_line(&mut reader).unwrap().unwrap(), b"version\n");
        assert!(shell_line(&mut reader).unwrap().is_none());
    }
}
