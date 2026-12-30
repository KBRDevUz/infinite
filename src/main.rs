use std::{env, fs, path::Path, process};

fn cli(args: &[String]) -> Result<String, String> {
    match args.get(1).map(String::as_str) {
        None | Some("help" | "--help") => Ok(
            "INFINITE experimental toolchain\nUsage: inf <run|run-ir|run-opt|check|ir|ir-opt|emit-rust> <file.inf> | inf build <file.inf> -o <output> | inf builtins | inf version\n".into()
        ),
        Some("version" | "--version") => Ok(format!("inf {}\n", env!("CARGO_PKG_VERSION"))),
        Some("builtins") => Ok(infinite::stdlib::catalog()),
        Some("build") => {
            if args.len()!=5 || args[3]!="-o" {return Err("usage: inf build <file.inf> -o <output>".into());}
            let path=&args[2];
            if Path::new(path).extension().and_then(|s|s.to_str())!=Some("inf"){return Err("source must have .inf extension".into());}
            let source=fs::read_to_string(path).map_err(|e|format!("cannot read {path}: {e}"))?;
            infinite::native::build(&source,Path::new(&args[4])).map_err(|e|format!("{path}:{e}"))?;
            Ok(format!("Built {}\n",args[4]))
        }
        Some(command @ ("run" | "run-ir" | "run-opt" | "check" | "ir" | "ir-opt" | "emit-rust")) => {
            if args.len() != 3 {
                return Err(format!("usage: inf {command} <file.inf>"));
            }
            let path = &args[2];
            if Path::new(path).extension().and_then(|s| s.to_str()) != Some("inf") {
                return Err("source must have .inf extension".into());
            }
            let source = fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
            if command == "run" {
                infinite::run(&source).map_err(|e| format!("{path}:{e}"))
            } else if command == "run-ir" {
                infinite::run_ir(&source).map_err(|e| format!("{path}:{e}"))
            } else if command == "run-opt" {
                infinite::run_optimized(&source).map_err(|e| format!("{path}:{e}"))
            } else if command == "emit-rust" {
                infinite::native::compile_source(&source).map_err(|e|format!("{path}:{e}"))
            } else if command == "ir-opt" {
                infinite::ir::compile(&source).and_then(|module| infinite::optimizer::optimize(&module)).map(|(module,_)| module.dump()).map_err(|e| format!("{path}:{e}"))
            } else if command == "ir" {
                infinite::ir::compile(&source).map(|ir| ir.dump()).map_err(|e| format!("{path}:{e}"))
            } else {
                infinite::check(&source).map_err(|e| format!("{path}:{e}"))?;
                Ok("OK\n".into())
            }
        }
        Some(other) => Err(format!("unknown command '{other}'; see inf help")),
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
