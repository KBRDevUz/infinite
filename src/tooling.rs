//! Local developer operations. No arbitrary shell evaluation or remote
//! telemetry. Native conformance artifacts are temporary and never cached.
use crate::{
    ir::Module,
    state::{Cache, CrashStore, StatePaths, StateResult},
};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

pub fn paths(args: &[String]) -> StateResult<String> {
    match args {
        [] => Ok(StatePaths::discover()?.describe()),
        [flag] if flag == "--init" => Ok(StatePaths::discover()?.initialize()?.describe()),
        _ => Err("usage: inf paths [--init]".into()),
    }
}

pub fn cache(args: &[String]) -> StateResult<String> {
    let cache = Cache::discover()?;
    match args {
        [command] if command == "status" => cache.status(),
        [command] if command == "list" => cache.list(),
        [command] if command == "verify" => cache.verify(),
        [command] if command == "prune" => {
            Ok(format!("Pruned {} cached object(s)\n", cache.prune(false)?))
        }
        [command, yes] if command == "clear" && yes == "--yes" => {
            Ok(format!("Removed {} cached object(s)\n", cache.prune(true)?))
        }
        [command, file, digest] if command == "import" => {
            cache.import(Path::new(file), digest)?;
            Ok("Imported SHA-256 verified object\n".into())
        }
        _ => Err("usage: inf cache status|list|verify|prune|clear --yes|import FILE SHA256".into()),
    }
}

pub fn diagnostics(args: &[String]) -> StateResult<String> {
    let store = CrashStore::discover()?;
    match args {
        [command] if command == "status" => store.status(),
        [command] if command == "list" => store.list(),
        [command] if command == "report" => {
            let path = store.report(
                "manual-health-report",
                "Local developer diagnostic; no guest code or process memory included",
            )?;
            Ok(format!("Report: {}\n", path.display()))
        }
        [command, name] if command == "show" => store.show(name),
        [command] if command == "prune" => {
            Ok(format!("Pruned {} report(s)\n", store.prune(false)?))
        }
        [command, yes] if command == "clear" && yes == "--yes" => {
            Ok(format!("Removed {} report(s)\n", store.prune(true)?))
        }
        [command, consent] if command == "dump" && consent == "--consent" => {
            let path = store.minidump()?;
            Ok(format!(
                "Private memory snapshot: {}\nDo not share without reviewing sensitive contents.\n",
                path.display()
            ))
        }
        _ => Err(
            "usage: inf diagnostics status|list|report|show NAME|prune|clear --yes|dump --consent"
                .into(),
        ),
    }
}

pub fn inspect(module: &Module) -> StateResult<String> {
    let (_, stats) = crate::optimizer::optimize(module).map_err(|error| error.to_string())?;
    let locals: usize = module
        .functions
        .iter()
        .map(|function| function.locals.len())
        .sum();
    Ok(format!(
        "Functions: {}\nRecords: {}\nLocal slots: {locals}\nIR instructions: {}\nOptimized instructions: {}\nConstants folded: {}\nBranches simplified: {}\nUnreachable removed: {}\nUnused literals removed: {}\nFallthrough jumps removed: {}\n",
        module.functions.len(), module.records.len(), stats.instructions_before,
        stats.instructions_after, stats.constants_folded, stats.branches_simplified,
        stats.unreachable_removed, stats.unused_literals_removed, stats.fallthrough_jumps_removed
    ))
}

struct TemporaryProgram {
    directory: PathBuf,
    executable: PathBuf,
}

impl TemporaryProgram {
    fn new() -> StateResult<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let directory = env::temp_dir().join(format!(
            "infinite-verify-{}-{now}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(&directory).map_err(|e| e.to_string())?;
        let executable = directory.join(if cfg!(windows) {
            "verify.exe"
        } else {
            "verify"
        });
        Ok(Self {
            directory,
            executable,
        })
    }
}

impl Drop for TemporaryProgram {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.executable);
        let _ = fs::remove_dir(&self.directory);
    }
}

/// The native image executes checked local code and the normal VM limits.
/// Never use this operation as a sandbox or run arbitrary foreign binaries.
pub fn verify_native(module: &Module, expected: &str) -> StateResult<()> {
    let (module, _) = crate::optimizer::optimize(module).map_err(|error| error.to_string())?;
    let artifact = TemporaryProgram::new()?;
    crate::native_image::build(&module, &artifact.executable)?;
    let output = Command::new(&artifact.executable)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        crate::state::log_abnormal_exit(output.status);
        return Err(format!(
            "Native verification process failed: {}",
            output.status
        ));
    }
    if output.stdout != expected.as_bytes() {
        return Err("Native output differs from the AST interpreter".into());
    }
    Ok(())
}

pub fn child(args: &[String], interactive: bool) -> StateResult<std::process::ExitStatus> {
    let executable = env::current_exe().map_err(|e| e.to_string())?;
    let status = Command::new(executable)
        .args(args)
        .stdin(if interactive {
            Stdio::inherit()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| e.to_string())?;
    crate::state::log_abnormal_exit(status);
    Ok(status)
}
