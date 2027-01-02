//! Private mutable developer state, separate from the installed toolchain.
//! Only recognized regular files are ever removed; symlinks/reparse points
//! and unrelated user files are deliberately not followed.
use std::{
    env, fs,
    fs::{File, Metadata, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub const CACHE_OBJECT_LIMIT: usize = 1_048_576;
const CACHE_BYTES: u64 = 64 * 1024 * 1024;
const CACHE_COUNT: usize = 256;
const DUMP_BYTES: u64 = 128 * 1024 * 1024;
const DUMP_COUNT: usize = 32;
const MAX_SCAN: usize = 4096;
const MAX_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const PENDING_AGE: Duration = Duration::from_secs(24 * 60 * 60);
static NEXT: AtomicU64 = AtomicU64::new(0);

pub type StateResult<T> = Result<T, String>;

#[derive(Clone, Debug)]
pub struct StatePaths {
    pub root: PathBuf,
    pub cache: PathBuf,
    pub crashdumps: PathBuf,
}

impl StatePaths {
    pub fn discover() -> StateResult<Self> {
        if let Some(path) = env::var_os("INFINITE_STATE_DIR") {
            return Self::at(PathBuf::from(path));
        }
        #[cfg(windows)]
        let root = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?)
            .join("INFINITE-data");
        #[cfg(target_os = "macos")]
        let root = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?)
            .join("Library/Application Support/INFINITE");
        #[cfg(all(not(windows), not(target_os = "macos")))]
        let root = env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .map(|path| path.join("infinite"))
            .or_else(|| {
                env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state/infinite"))
            })
            .ok_or("HOME or XDG_STATE_HOME is required")?;
        Self::at(root)
    }

    pub fn at(root: PathBuf) -> StateResult<Self> {
        if !root.is_absolute() || root.file_name().is_none() {
            return Err("INFINITE state directory must be an absolute non-root path".into());
        }
        if root
            .components()
            .any(|part| matches!(part, std::path::Component::ParentDir))
        {
            return Err("INFINITE state path cannot contain parent traversal".into());
        }
        Ok(Self {
            cache: root.join("cache"),
            crashdumps: root.join("crashdumps"),
            root,
        })
    }

    pub fn initialize(&self) -> StateResult<Self> {
        let parent = self.root.parent().ok_or("State directory has no parent")?;
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let parent = fs::canonicalize(parent).map_err(|e| e.to_string())?;
        let root = parent.join(self.root.file_name().ok_or("Invalid state directory")?);
        let paths = Self::at(root)?;
        ensure_directory(&paths.root)?;
        ensure_directory(&paths.cache)?;
        ensure_directory(&paths.crashdumps)?;
        Ok(paths)
    }

    pub fn describe(&self) -> String {
        format!(
            "State: {}\nCache: {}\nCrash dumps: {}\n",
            self.root.display(),
            self.cache.display(),
            self.crashdumps.display()
        )
    }
}

fn linked(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    metadata.file_type().is_symlink()
}

pub(crate) fn private_dir_builder() -> fs::DirBuilder {
    let builder = fs::DirBuilder::new();
    #[cfg(unix)]
    let builder = {
        use std::os::unix::fs::DirBuilderExt;
        let mut builder = builder;
        builder.mode(0o700);
        builder
    };
    builder
}

pub(crate) fn ensure_directory(path: &Path) -> StateResult<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() && !linked(&metadata) => Ok(()),
        Ok(_) => Err(format!("Not a real state directory: {}", path.display())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            match private_dir_builder().create(path) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    let metadata = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
                    if metadata.is_dir() && !linked(&metadata) {
                        Ok(())
                    } else {
                        Err("State directory replaced by a link or file".into())
                    }
                }
                Err(error) => Err(error.to_string()),
            }
        }
        Err(error) => Err(error.to_string()),
    }
}

pub(crate) fn real_file(path: &Path) -> StateResult<Option<Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !linked(&metadata) => Ok(Some(metadata)),
        Ok(_) => Err("Refusing a linked or non-regular state file".into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

pub(crate) fn open_new(path: &Path) -> StateResult<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path).map_err(|e| e.to_string())
}

pub(crate) fn token() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!(
        "{}-{}-{}",
        now,
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

pub(crate) fn read_limited(path: &Path, limit: usize) -> StateResult<Vec<u8>> {
    let metadata = real_file(path)?.ok_or("State file not found")?;
    if metadata.len() > limit as u64 {
        return Err("State file exceeds its size limit".into());
    }
    let file = File::open(path).map_err(|e| e.to_string())?;
    let metadata = file.metadata().map_err(|e| e.to_string())?;
    if !metadata.is_file() || linked(&metadata) {
        return Err("State file changed during open".into());
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > limit {
        return Err("State file exceeds its size limit".into());
    }
    Ok(bytes)
}

pub fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn cache_name(value: &str) -> bool {
    value
        .strip_suffix(".blob")
        .is_some_and(|v| valid_digest(v) && v.bytes().all(|b| !b.is_ascii_uppercase()))
}

fn crash_name(value: &str) -> bool {
    let key = value
        .strip_prefix("report-")
        .and_then(|name| name.strip_suffix(".txt"))
        .or_else(|| {
            value
                .strip_prefix("dump-")
                .and_then(|name| name.strip_suffix(".dmp"))
        });
    key.is_some_and(numeric_token)
}

fn numeric_token(key: &str) -> bool {
    let parts: Vec<_> = key.split('-').collect();
    parts.len() == 3
        && parts.iter().all(|part| {
            !part.is_empty() && part.len() <= 40 && part.bytes().all(|b| b.is_ascii_digit())
        })
}

fn pending_name(value: &str) -> bool {
    value.strip_prefix("pending-").is_some_and(numeric_token)
}

#[derive(Debug)]
pub struct Entry {
    pub name: String,
    pub bytes: u64,
    modified: SystemTime,
}

fn entries(directory: &Path, recognized: fn(&str) -> bool) -> StateResult<Vec<Entry>> {
    scan_entries(directory, recognized, false)
}

fn scan_entries(
    directory: &Path,
    recognized: fn(&str) -> bool,
    strict: bool,
) -> StateResult<Vec<Entry>> {
    ensure_directory(directory)?;
    let mut result = Vec::new();
    for (index, entry) in fs::read_dir(directory)
        .map_err(|e| e.to_string())?
        .enumerate()
    {
        if index >= MAX_SCAN {
            return Err("State directory exceeds safe scan limit; inspect it manually".into());
        }
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        let Some(name) = name.to_str().filter(|name| recognized(name)) else {
            continue;
        };
        // A suspicious entry is never treated as owned data.
        let metadata = match real_file(&entry.path()) {
            Ok(Some(metadata)) => metadata,
            Ok(None) => continue,
            Err(error) if strict => return Err(format!("Invalid state entry {name}: {error}")),
            Err(_) => continue,
        };
        result.push(Entry {
            name: name.to_owned(),
            bytes: metadata.len(),
            modified: metadata.modified().unwrap_or(UNIX_EPOCH),
        });
    }
    result.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(result)
}

fn remove_entry(directory: &Path, name: &str, recognized: fn(&str) -> bool) -> StateResult<()> {
    if !recognized(name) {
        return Err("Invalid managed state filename".into());
    }
    ensure_directory(directory)?;
    let path = directory.join(name);
    if real_file(&path)?.is_some() {
        fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn remove_old(
    directory: &Path,
    recognized: fn(&str) -> bool,
    byte_limit: u64,
    count_limit: usize,
    all: bool,
) -> StateResult<usize> {
    let mut files = entries(directory, recognized)?;
    files.sort_by_key(|entry| entry.modified);
    let mut bytes = files
        .iter()
        .fold(0u64, |sum, entry| sum.saturating_add(entry.bytes));
    let mut count = files.len();
    let mut removed = 0;
    for file in files {
        let expired = file.modified.elapsed().is_ok_and(|age| age > MAX_AGE);
        if all || expired || bytes > byte_limit || count > count_limit {
            remove_entry(directory, &file.name, recognized)?;
            bytes = bytes.saturating_sub(file.bytes);
            count -= 1;
            removed += 1;
        }
    }
    Ok(removed)
}

fn prune_pending(directory: &Path) -> StateResult<usize> {
    let mut removed = 0;
    for entry in entries(directory, pending_name)? {
        if entry.modified.elapsed().is_ok_and(|age| age > PENDING_AGE) {
            remove_entry(directory, &entry.name, pending_name)?;
            removed += 1;
        }
    }
    Ok(removed)
}

fn summary(directory: &Path, files: &[Entry]) -> String {
    let bytes = files
        .iter()
        .fold(0u64, |sum, entry| sum.saturating_add(entry.bytes));
    format!(
        "Directory: {}\nFiles: {}\nBytes: {bytes}\n",
        directory.display(),
        files.len()
    )
}

fn listing(files: &[Entry]) -> String {
    files
        .iter()
        .map(|entry| format!("{}\t{}\n", entry.name, entry.bytes))
        .collect()
}

pub struct Cache {
    directory: PathBuf,
}

impl Cache {
    pub fn open(paths: &StatePaths) -> StateResult<Self> {
        Ok(Self {
            directory: paths.initialize()?.cache,
        })
    }

    pub fn discover() -> StateResult<Self> {
        Self::open(&StatePaths::discover()?)
    }

    fn path(&self, digest: &str) -> StateResult<PathBuf> {
        if !valid_digest(digest) {
            return Err("Cache key must be an explicit SHA-256 digest".into());
        }
        ensure_directory(&self.directory)?;
        Ok(self
            .directory
            .join(format!("{}.blob", digest.to_ascii_lowercase())))
    }

    /// A cached object is only usable with an externally supplied matching pin.
    pub fn get(&self, digest: &str, limit: usize) -> StateResult<Option<Vec<u8>>> {
        let path = self.path(digest)?;
        if real_file(&path)?.is_none() {
            return Ok(None);
        }
        let bytes = read_limited(&path, limit.min(CACHE_OBJECT_LIMIT))?;
        if !crate::digest::sha256(&bytes).eq_ignore_ascii_case(digest) {
            return Err("Cached object SHA-256 mismatch".into());
        }
        Ok(Some(bytes))
    }

    pub fn put(&self, digest: &str, bytes: &[u8]) -> StateResult<()> {
        let path = self.path(digest)?;
        if bytes.len() > CACHE_OBJECT_LIMIT
            || !crate::digest::sha256(bytes).eq_ignore_ascii_case(digest)
        {
            return Err("Cache object exceeds limit or does not match the supplied SHA-256".into());
        }
        if self
            .get(digest, CACHE_OBJECT_LIMIT)
            .is_ok_and(|value| value.is_some())
        {
            return Ok(());
        }
        // A corrupt regular cache object can be repaired, but a linked file
        // cannot be overwritten. The temp file is exclusively created and
        // published without replacing a concurrently written valid object.
        if real_file(&path)?.is_some() {
            fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        prune_pending(&self.directory)?;
        remove_old(
            &self.directory,
            cache_name,
            CACHE_BYTES - bytes.len() as u64,
            CACHE_COUNT - 1,
            false,
        )?;
        let temporary = self.directory.join(format!("pending-{}", token()));
        let mut file = open_new(&temporary)?;
        let result = (|| {
            file.write_all(bytes).map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
            drop(file);
            match fs::hard_link(&temporary, &path) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    if self
                        .get(digest, CACHE_OBJECT_LIMIT)
                        .is_ok_and(|value| value.is_some())
                    {
                        Ok(())
                    } else {
                        Err("Concurrent cache object failed digest validation".into())
                    }
                }
                Err(error) => Err(error.to_string()),
            }
        })();
        let _ = fs::remove_file(temporary);
        result
    }

    pub fn status(&self) -> StateResult<String> {
        Ok(summary(
            &self.directory,
            &entries(&self.directory, cache_name)?,
        ))
    }

    pub fn list(&self) -> StateResult<String> {
        Ok(listing(&entries(&self.directory, cache_name)?))
    }

    pub fn verify(&self) -> StateResult<String> {
        let files = scan_entries(&self.directory, cache_name, true)?;
        let mut invalid = 0;
        for entry in &files {
            let digest = entry
                .name
                .strip_suffix(".blob")
                .ok_or("Invalid cache filename")?;
            if !self
                .get(digest, CACHE_OBJECT_LIMIT)
                .is_ok_and(|value| value.is_some())
            {
                invalid += 1;
            }
        }
        if invalid != 0 {
            return Err(format!(
                "Cache verification: {invalid} corrupt object(s) out of {}",
                files.len()
            ));
        }
        Ok(format!(
            "Cache verification: {} valid object(s)\n",
            files.len()
        ))
    }

    pub fn prune(&self, all: bool) -> StateResult<usize> {
        let pending = prune_pending(&self.directory)?;
        let removed = remove_old(&self.directory, cache_name, CACHE_BYTES, CACHE_COUNT, all)?;
        Ok(pending + removed)
    }

    pub fn import(&self, path: &Path, digest: &str) -> StateResult<()> {
        let bytes = read_limited(path, CACHE_OBJECT_LIMIT)?;
        self.put(digest, &bytes)
    }
}

pub struct CrashStore {
    directory: PathBuf,
}

impl CrashStore {
    pub fn open(paths: &StatePaths) -> StateResult<Self> {
        Ok(Self {
            directory: paths.initialize()?.crashdumps,
        })
    }

    pub fn discover() -> StateResult<Self> {
        Self::open(&StatePaths::discover()?)
    }

    pub fn report(&self, kind: &str, detail: &str) -> StateResult<PathBuf> {
        // The callers supply only diagnostics metadata: no argument values,
        // source, tokens, environment contents or raw panic payloads.
        if kind.len() > 64
            || detail.len() > 2048
            || kind.contains(['\n', '\r'])
            || detail.contains(['\n', '\r'])
        {
            return Err("Invalid or oversized crash metadata".into());
        }
        remove_old(
            &self.directory,
            crash_name,
            DUMP_BYTES - 4096,
            DUMP_COUNT - 1,
            false,
        )?;
        let path = self.directory.join(format!("report-{}.txt", token()));
        let unix_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let message = format!(
            "INFINITE diagnostic v1\nVersion: {}\nHost: {}/{}\nTime (UTC epoch seconds): {unix_time}\nProcess ID: {}\nKind: {kind}\nDetail: {detail}\n",
            env!("CARGO_PKG_VERSION"), env::consts::OS, env::consts::ARCH, std::process::id()
        );
        let mut file = open_new(&path)?;
        file.write_all(message.as_bytes())
            .map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        Ok(path)
    }

    pub fn status(&self) -> StateResult<String> {
        Ok(summary(
            &self.directory,
            &entries(&self.directory, crash_name)?,
        ))
    }

    pub fn list(&self) -> StateResult<String> {
        Ok(listing(&entries(&self.directory, crash_name)?))
    }

    pub fn show(&self, name: &str) -> StateResult<String> {
        if !crash_name(name) || !name.ends_with(".txt") {
            return Err("Expected a managed text report filename; memory dumps are binary".into());
        }
        ensure_directory(&self.directory)?;
        String::from_utf8(read_limited(&self.directory.join(name), 4096)?)
            .map_err(|_| "Invalid report encoding".into())
    }

    pub fn prune(&self, all: bool) -> StateResult<usize> {
        remove_old(&self.directory, crash_name, DUMP_BYTES, DUMP_COUNT, all)
    }

    #[cfg(windows)]
    pub fn minidump(&self) -> StateResult<PathBuf> {
        use std::{ffi::c_void, os::windows::io::AsRawHandle};
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentProcess() -> *mut c_void;
            fn GetCurrentProcessId() -> u32;
        }
        #[link(name = "dbghelp")]
        extern "system" {
            fn MiniDumpWriteDump(
                process: *mut c_void,
                pid: u32,
                file: *mut c_void,
                dump_type: u32,
                exception: *const c_void,
                streams: *const c_void,
                callback: *const c_void,
            ) -> i32;
        }
        static DUMP_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = DUMP_LOCK
            .try_lock()
            .map_err(|_| "Another native dump is already in progress")?;
        // MiniDumpNormal only. This is an explicit private snapshot of our
        // process, not a privileged or arbitrary process dump.
        remove_old(
            &self.directory,
            crash_name,
            DUMP_BYTES - 64 * 1024 * 1024,
            DUMP_COUNT - 1,
            false,
        )?;
        let path = self.directory.join(format!("dump-{}.dmp", token()));
        let file = open_new(&path)?;
        let ok = unsafe {
            MiniDumpWriteDump(
                GetCurrentProcess(),
                GetCurrentProcessId(),
                file.as_raw_handle(),
                0,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
            )
        };
        let size = file
            .metadata()
            .map(|metadata| metadata.len())
            .unwrap_or(u64::MAX);
        drop(file);
        if ok == 0 || size == 0 || size > 64 * 1024 * 1024 {
            let _ = fs::remove_file(&path);
            return Err("Windows minidump failed or exceeded the 64 MiB limit".into());
        }
        Ok(path)
    }

    #[cfg(not(windows))]
    pub fn minidump(&self) -> StateResult<PathBuf> {
        Err("Native memory minidumps are available on Windows only; use local text diagnostics here".into())
    }
}

/// Install a best-effort local panic report hook without changing the original
/// panic behavior. No panic payload or source code is persisted by default.
pub fn install_panic_hook() {
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if env::var_os("INFINITE_CRASH_REPORTS").is_none_or(|value| value != "0") {
                let detail = info.location().map_or_else(
                    || "Location unavailable".into(),
                    |location| {
                        let file = Path::new(location.file())
                            .file_name()
                            .and_then(|name| name.to_str())
                            .unwrap_or("unknown");
                        format!("{file}:{}:{}", location.line(), location.column())
                    },
                );
                if let Ok(store) = CrashStore::discover() {
                    let _ = store.report("rust-panic", &detail);
                    #[cfg(windows)]
                    if env::var_os("INFINITE_MINIDUMP").is_some_and(|value| value == "1") {
                        let _ = store.minidump();
                    }
                }
            }
            previous(info);
        }));
    });
}

pub fn log_abnormal_exit(status: std::process::ExitStatus) {
    // Expected CLI validation errors use status 1; don't label those crashes.
    if status.success()
        || status.code() == Some(1)
        || env::var_os("INFINITE_CRASH_REPORTS").is_some_and(|value| value == "0")
    {
        return;
    }
    if let Ok(store) = CrashStore::discover() {
        let _ = store.report("abnormal-child-exit", &status.to_string());
    }
}
