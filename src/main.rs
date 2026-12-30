use infinite::project::{self, Project};
use std::{
    env,
    path::Path,
    process::{self, Command},
};

fn project_target(path: &Path) -> bool {
    path.is_dir() || path.file_name().and_then(|x| x.to_str()) == Some("inf.toml")
}

fn read_source(path: &Path) -> Result<String, String> {
    if path.extension().and_then(|s| s.to_str()) != Some("inf") {
        return Err("source must have .inf extension".into());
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
        _ => "not available (native build requires host rustc; interpreter remains usable)".into(),
    };
    let curl = match Command::new("curl").arg("--version").output() {
        Ok(output) if output.status.success() => "available",
        _ => "missing (required only for remote packages)",
    };
    format!("INFINITE {}\nHost: {} {}\nInterpreter: available\nIR VM: available\nOptimizer: available\nNative compiler: {rust}\nPackages: local and HTTPS hash-pinned leaf libraries\nHTTPS downloader (curl): {curl}\n",env!("CARGO_PKG_VERSION"),env::consts::OS,env::consts::ARCH)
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
    let usage = "usage: inf serve <source.inf> <port> --route GET /path handler text [--route ...] [--token-env NAME] [--max-requests N]";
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

fn package_cli(args: &[String]) -> Result<String, String> {
    match args {
        [command] if command == "list" => Ok(infinite::packages::BUNDLED.join("\n") + "\n"),
        [command, root, name] if command == "builtin" => {
            infinite::packages::builtin(Path::new(root), name)?;
            Ok(format!("Installed bundled package {name} and updated inf.lock\n"))
        }
        [command, root, alias, path] if command == "add" => {
            project::add_local_library(Path::new(root), alias, Path::new(path))?;
            Ok(format!("Installed {alias} and updated inf.lock\n"))
        }
        [command, root, alias, url, manifest, source] if command == "install" => {
            infinite::packages::install(Path::new(root), alias, url, manifest, source)?;
            Ok(format!("Installed verified {alias} and updated inf.lock\n"))
        }
        _ => Err("usage: inf pkg list | builtin <project> <name> | add <project> <alias> <library-dir> | install <project> <alias> <https-base-url> <manifest-sha256> <source-sha256>".into()),
    }
}

fn cli(args: &[String]) -> Result<String, String> {
    match args.get(1).map(String::as_str){
        None|Some("help"|"--help")=>Ok("INFINITE experimental toolchain\nUsage:\n  inf <run|run-ir|run-opt|check|ir|ir-opt|emit-rust> [file.inf|project]\n  inf build [file.inf|project] -o <output>\n  inf web-build <entry.inf|entry.html> <style.css|style.scss> -o <directory> [--script app.js] [--sass executable]\n  inf serve <source.inf> <port> --route GET /path handler text [--route ...] [--token-env NAME] [--max-requests N]\n  inf new <directory>\n  inf lock [project]\n  inf source-map [project]\n  inf check-native [file.inf|project]\n  inf sandbox <file.inf> (Linux)\n  inf pkg list | builtin <project> <name> | add <project> <alias> <library-dir> | install <project> <alias> <https-base-url> <manifest-sha256> <source-sha256>\n  inf doctor | inf builtins | inf version\n".into()),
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
        Some("sandbox") if args.len() == 3 => {
            infinite::sandbox::run(Path::new(&args[2]))?;
            Ok(String::new())
        }
        Some("pkg") => package_cli(&args[2..]),
        Some("serve") => serve_cli(&args[2..]),
        Some("web-build") => {
            if args.len() < 6 || args[4] != "-o" {
                return Err("usage: inf web-build <entry.inf|entry.html> <style.css|style.scss> -o <directory> [--script app.js] [--sass executable]".into());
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
        Some("build")=>{
            let (path,output)=match &args[2..]{
                [flag,output] if flag=="-o"=>(Path::new("."),Path::new(output)),
                [path,flag,output] if flag=="-o"=>(Path::new(path),Path::new(output)),
                _=>return Err("usage: inf build [file.inf|project] -o <output>".into()),
            };
            infinite::native::compiler()?;
            if project_target(path){Project::load(path)?.build(output)?;}
            else{infinite::native::build(&read_source(path)?,output).map_err(|e|format!("{}:{e}",path.display()))?;}
            Ok(format!("Built {}\n",output.display()))
        }
        Some(command @ ("run"|"run-ir"|"run-opt"|"check"|"ir"|"ir-opt"|"emit-rust"))=>{
            if args.len()>3{return Err(format!("usage: inf {command} [file.inf|project]"));}
            execute(command,Path::new(args.get(2).map_or(".",String::as_str)))
        }
        Some(other)=>Err(format!("unknown command or invalid arguments '{other}'; see inf help")),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match cli(&args) {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("error: {error}");
            process::exit(1);
        }
    }
}
