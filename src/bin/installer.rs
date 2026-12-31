// The installer and its managed uninstaller are GUI executables on Windows.
// Redirected CLI streams still work; explicit terminal mode may attach to the
// invoking console, but a double-click never allocates a console.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use std::{
    collections::BTreeSet,
    env, fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process::{self, Command},
};

#[path = "installer/extensions.rs"]
mod extensions;
#[path = "installer/gui.rs"]
mod gui;
#[path = "installer/i18n.rs"]
mod i18n;
#[path = "installer/location.rs"]
mod location;
#[path = "installer/update.rs"]
mod update;
use i18n::{affirmative, tr, Msg};
type Lang = usize;

fn quiet_command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    cmd
}

#[cfg(windows)]
fn attach_cli_console() {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetStdHandle(which: u32) -> *mut c_void;
        fn AttachConsole(process: u32) -> i32;
    }
    // Do not replace valid redirected streams used by scripts or CI.
    unsafe {
        let missing = |which| {
            let handle = GetStdHandle(which);
            handle.is_null() || handle as isize == -1
        };
        if missing(-10i32 as u32) && missing(-11i32 as u32) && missing(-12i32 as u32) {
            AttachConsole(u32::MAX); // ATTACH_PARENT_PROCESS; never AllocConsole.
        }
    }
}

#[cfg(windows)]
static GUI_ERROR_SHOWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(windows)]
fn graphical_error(language: Lang, error: &str) {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            owner: *mut c_void,
            text: *const u16,
            title: *const u16,
            style: u32,
        ) -> i32;
    }
    let title: Vec<u16> = format!("INFINITE — {}", tr(language, Msg::Error))
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let text: Vec<u16> = error
        .replace('\0', "�")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), 0x10);
    }
}

const MAGIC: &[u8] = b"INFINITE-SETUP-1";
const MARKER: &str = ".infinite-install";
const LIMIT: usize = 512 * 1024 * 1024;
const LANGUAGES: [&str; 11] = [
    "en", "uz", "ru", "zh", "es", "hi", "ar", "fr", "pt", "de", "ja",
];
const NAMES: [&str; 11] = [
    "English",
    "O‘zbekcha",
    "Русский",
    "中文",
    "Español",
    "हिन्दी",
    "العربية",
    "Français",
    "Português",
    "Deutsch",
    "日本語",
];

fn safe_path(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 240
        && name.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.ends_with(['.', ' '])
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                && !matches!(
                    part.split('.')
                        .next()
                        .unwrap_or("")
                        .to_ascii_uppercase()
                        .as_str(),
                    "CON"
                        | "PRN"
                        | "AUX"
                        | "NUL"
                        | "COM1"
                        | "COM2"
                        | "COM3"
                        | "COM4"
                        | "COM5"
                        | "COM6"
                        | "COM7"
                        | "COM8"
                        | "COM9"
                        | "LPT1"
                        | "LPT2"
                        | "LPT3"
                        | "LPT4"
                        | "LPT5"
                        | "LPT6"
                        | "LPT7"
                        | "LPT8"
                        | "LPT9"
                )
        })
}

fn take<'a>(cursor: &mut &'a [u8], count: usize) -> Result<&'a [u8], String> {
    if cursor.len() < count {
        return Err("Truncated installer payload".into());
    }
    let (value, rest) = cursor.split_at(count);
    *cursor = rest;
    Ok(value)
}

fn payload(mut bytes: &[u8]) -> Result<Vec<(&str, &[u8])>, String> {
    if bytes.len() > LIMIT || take(&mut bytes, MAGIC.len())? != MAGIC {
        return Err("Invalid installer payload".into());
    }
    let count = u32::from_le_bytes(take(&mut bytes, 4)?.try_into().unwrap());
    if count == 0 || count > 10000 {
        return Err("Invalid installer file count".into());
    }
    let mut seen = BTreeSet::new();
    let mut records = Vec::new();
    for _ in 0..count {
        let length = u16::from_le_bytes(take(&mut bytes, 2)?.try_into().unwrap()) as usize;
        let size = u32::from_le_bytes(take(&mut bytes, 4)?.try_into().unwrap()) as usize;
        let name = std::str::from_utf8(take(&mut bytes, length)?).map_err(|e| e.to_string())?;
        if !safe_path(name) || update::reserved(name) || !seen.insert(name.to_ascii_lowercase()) {
            return Err(format!("Unsafe or duplicate installer path: {name}"));
        }
        records.push((name, take(&mut bytes, size)?));
    }
    if !bytes.is_empty() {
        return Err("Trailing installer payload data".into());
    }
    Ok(records)
}

fn embedded(bytes: &[u8]) -> Result<&[u8], String> {
    let footer = MAGIC.len() + 8;
    if bytes.len() < footer || !bytes.ends_with(MAGIC) {
        return Err("Installer has no embedded payload".into());
    }
    let end = bytes.len() - footer;
    let size = u64::from_le_bytes(bytes[end..end + 8].try_into().unwrap());
    let size = usize::try_from(size).map_err(|_| "Payload too large")?;
    if size > LIMIT || size > end {
        return Err("Invalid payload bounds".into());
    }
    Ok(&bytes[end - size..end])
}

fn locale_index(value: &str) -> Option<usize> {
    let language = value.split(['_', '-', '.']).next()?.to_ascii_lowercase();
    LANGUAGES.iter().position(|item| *item == language)
}

#[cfg(windows)]
fn os_locale() -> String {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultLocaleName(name: *mut u16, count: i32) -> i32;
    }
    let mut value = [0u16; 85];
    let count = unsafe { GetUserDefaultLocaleName(value.as_mut_ptr(), value.len() as i32) };
    if count > 1 {
        String::from_utf16_lossy(&value[..count as usize - 1])
    } else {
        "en".into()
    }
}

#[cfg(not(windows))]
fn os_locale() -> String {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = env::var(key) {
            if locale_index(&value).is_some() {
                return value;
            }
        }
    }
    if cfg!(target_os = "macos") {
        if let Ok(output) = Command::new("/usr/bin/defaults")
            .args(["read", "-g", "AppleLocale"])
            .output()
        {
            if output.status.success() {
                return String::from_utf8_lossy(&output.stdout).trim().into();
            }
        }
    }
    "en".into()
}

fn input(prompt: &str) -> Result<String, String> {
    print!("{prompt} ");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut value = String::new();
    io::stdin()
        .read_line(&mut value)
        .map_err(|e| e.to_string())?;
    Ok(value.trim().to_owned())
}

fn yes(language: Lang, prompt: Msg) -> Result<bool, String> {
    Ok(affirmative(language, &input(tr(language, prompt))?))
}

fn display_path(path: &Path) -> String {
    let value = path.to_string_lossy();
    #[cfg(windows)]
    {
        if let Some(unc) = value.strip_prefix(r"\\?\UNC\") {
            return format!(r"\\{unc}");
        }
        if let Some(normal) = value.strip_prefix(r"\\?\") {
            return normal.to_owned();
        }
    }
    value.into_owned()
}

fn print_detail(language: Lang, message: Msg, error: impl std::fmt::Display) {
    eprintln!(
        "{} {}: {}",
        tr(language, message),
        tr(language, Msg::Technical),
        error
    );
}

fn unsafe_node(path: &Path) -> bool {
    if let Ok(metadata) = fs::symlink_metadata(path) {
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                return true;
            }
        }
        metadata.file_type().is_symlink()
    } else {
        false
    }
}

fn check_path(root: &Path, name: &str) -> Result<PathBuf, String> {
    if !safe_path(name) || unsafe_node(root) {
        return Err("Unsafe installation path".into());
    }
    let mut path = root.to_path_buf();
    for part in name.split('/') {
        path.push(part);
        if unsafe_node(&path) {
            return Err(format!(
                "Refusing linked or reparse path: {}",
                path.display()
            ));
        }
    }
    Ok(path)
}

fn selected(name: &str, language: usize) -> bool {
    !name.starts_with("docs/") || name.starts_with(&format!("docs/{}/", LANGUAGES[language]))
}

#[cfg(unix)]
fn executable(name: &str) -> bool {
    matches!(name, "inf" | "uninstall") || name.ends_with(".sh") || name.ends_with(".command")
}

fn install_files(root: &Path, records: &[(&str, &[u8])], language: usize) -> Result<(), String> {
    let names: Vec<&str> = records
        .iter()
        .filter(|(name, _)| selected(name, language))
        .map(|(name, _)| *name)
        .collect();
    let cli = if cfg!(windows) { "inf.exe" } else { "inf" };
    let uninstaller = if cfg!(windows) {
        "uninstall.exe"
    } else {
        "uninstall"
    };
    if !names.contains(&cli)
        || !names.contains(&uninstaller)
        || !names.contains(&format!("docs/{}/START.md", LANGUAGES[language]).as_str())
    {
        return Err("Missing required installer payload".into());
    }
    if fs::symlink_metadata(root).is_ok() {
        return Err(format!(
            "{} already exists. Uninstall first; existing files were not changed.",
            root.display()
        ));
    }
    fs::create_dir_all(root.parent().ok_or("Invalid install root")?).map_err(|e| e.to_string())?;
    fs::create_dir(root).map_err(|e| e.to_string())?;
    let result = (|| {
        for (name, data) in records.iter().filter(|(name, _)| selected(name, language)) {
            let path = check_path(root, name)?;
            fs::create_dir_all(path.parent().ok_or("Missing parent")?)
                .map_err(|e| e.to_string())?;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .map_err(|e| e.to_string())?;
            file.write_all(data).map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
            #[cfg(unix)]
            if executable(name) {
                use std::os::unix::fs::PermissionsExt;
                file.set_permissions(fs::Permissions::from_mode(0o755))
                    .map_err(|e| e.to_string())?;
            }
        }
        let mut manifest = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(root.join(MARKER))
            .map_err(|e| e.to_string())?;
        write!(manifest, "INFINITE setup 1\n{}\n", names.join("\n")).map_err(|e| e.to_string())?;
        manifest.sync_all().map_err(|e| e.to_string())
    })();
    if result.is_err() {
        // Never recursively remove unexpected files, even on a failed installation.
        let _ = remove_files(root, &names);
        let _ = fs::remove_file(root.join(MARKER));
        let _ = fs::remove_dir(root);
    }
    result
}

fn prune_dirs(root: &Path, names: &[&str]) {
    let mut directories = BTreeSet::new();
    for name in names {
        let Ok(path) = check_path(root, name) else {
            continue;
        };
        let mut parent = path.parent();
        while let Some(dir) = parent {
            if dir == root {
                break;
            }
            directories.insert(dir.to_path_buf());
            parent = dir.parent();
        }
    }
    let mut dirs: Vec<_> = directories.into_iter().collect();
    dirs.sort_by_key(|dir| std::cmp::Reverse(dir.components().count()));
    for dir in dirs {
        let _ = fs::remove_dir(dir);
    }
}

fn remove_files(root: &Path, names: &[&str]) -> Result<(), String> {
    let mut paths = Vec::new();
    for name in names {
        let path = check_path(root, name)?;
        paths.push(path);
    }
    for path in paths {
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{}: {error}", path.display())),
        }
    }
    prune_dirs(root, names);
    Ok(())
}

#[cfg(windows)]
fn configure_path(root: &Path, remove: bool, _language: Lang) -> Result<(), String> {
    let marker = check_path(root, ".infinite-path-added")?;
    if remove && !marker.is_file() {
        return Ok(());
    }
    let script = if remove {
        "$ErrorActionPreference='Stop'; $p=[Environment]::GetEnvironmentVariable('Path','User'); $a=@($p -split ';' | Where-Object { $_ -and $_ -ine $env:INFINITE_SETUP_ROOT }); [Environment]::SetEnvironmentVariable('Path',($a -join ';'),'User')"
    } else {
        "$ErrorActionPreference='Stop'; $p=[Environment]::GetEnvironmentVariable('Path','User'); $a=@($p -split ';' | Where-Object { $_ }); if ($a -icontains $env:INFINITE_SETUP_ROOT) { exit 10 }; [Environment]::SetEnvironmentVariable('Path',(($a + $env:INFINITE_SETUP_ROOT) -join ';'),'User')"
    };
    let output = quiet_command(
        PathBuf::from(env::var_os("SystemRoot").ok_or("SystemRoot is not set")?)
            .join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
    )
    .args(["-NoProfile", "-NonInteractive", "-Command", script])
    .env("INFINITE_SETUP_ROOT", display_path(root))
    .output()
    .map_err(|e| e.to_string())?;
    if !remove && output.status.code() == Some(10) {
        return Ok(());
    }
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    if remove {
        fs::remove_file(marker).map_err(|e| e.to_string())
    } else {
        fs::write(marker, b"PATH added\n").map_err(|e| e.to_string())
    }
}

#[cfg(unix)]
fn configure_path(root: &Path, remove: bool, language: Lang) -> Result<(), String> {
    let home = env::var_os("HOME").ok_or("HOME is not set")?;
    let link = PathBuf::from(home).join(".local/bin/inf");
    let target = root.join("inf");
    if remove {
        if fs::read_link(&link).is_ok_and(|value| value == target) {
            fs::remove_file(link).map_err(|e| e.to_string())?;
        }
    } else {
        fs::create_dir_all(link.parent().ok_or("Missing bin directory")?)
            .map_err(|e| e.to_string())?;
        if fs::symlink_metadata(&link).is_ok() {
            if !fs::read_link(&link).is_ok_and(|value| value == target) {
                println!(
                    "{}: {}",
                    tr(language, Msg::ExistingPath),
                    display_path(&link)
                );
            }
        } else {
            std::os::unix::fs::symlink(target, link).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn uninstall(root: &Path, worker: bool, language: Lang) -> Result<(), String> {
    if update::has_lock(root) {
        return Err(tr(language, Msg::Busy).into());
    }
    let marker = check_path(root, MARKER)?;
    let owned = update::managed_names(root).map_err(|_| tr(language, Msg::Unmanaged))?;
    let names: Vec<&str> = owned.iter().map(String::as_str).collect();
    #[cfg(windows)]
    if !worker {
        // Run from a temporary copy so the installed EXE is not locked during removal.
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let temp = env::temp_dir().join(format!("infinite-remove-{}-{timestamp}", process::id()));
        fs::create_dir(&temp).map_err(|e| e.to_string())?;
        let copy = temp.join("uninstall-worker.exe");
        fs::copy(env::current_exe().map_err(|e| e.to_string())?, &copy)
            .map_err(|e| e.to_string())?;
        use std::os::windows::process::CommandExt;
        let log_path = temp.join("uninstall.log");
        let log = fs::File::create(&log_path).map_err(|e| e.to_string())?;
        let stderr = log.try_clone().map_err(|e| e.to_string())?;
        Command::new(copy)
            .current_dir(&temp)
            .args(["--uninstall-worker", "--lang", LANGUAGES[language], "--dir"])
            .arg(root)
            .creation_flags(0x08000000) // CREATE_NO_WINDOW: survive the setup console closing.
            .stdin(process::Stdio::null())
            .stdout(log)
            .stderr(stderr)
            .spawn()
            .map_err(|e| e.to_string())?;
        println!(
            "{}: {}",
            tr(language, Msg::UninstallStarted),
            display_path(&log_path)
        );
        return Ok(());
    }
    #[cfg(not(windows))]
    let _ = worker;
    configure_path(root, true, language)?;
    if cfg!(windows) {
        let launcher = check_path(root, "uninstall.exe")?;
        for _ in 0..100 {
            if !launcher.exists() || fs::remove_file(&launcher).is_ok() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    remove_files(root, &names)?;
    fs::remove_file(marker).map_err(|e| e.to_string())?;
    let _ = fs::remove_dir(root);
    location::forget(root);
    println!("{}", tr(language, Msg::Removed));
    Ok(())
}

fn editor_candidates(name: &str) -> Vec<PathBuf> {
    let commands = if cfg!(windows) {
        vec![format!("{name}.cmd"), format!("{name}.exe")]
    } else {
        vec![name.to_owned()]
    };
    let mut paths: Vec<PathBuf> = env::var_os("PATH")
        .map(|p| env::split_paths(&p).collect())
        .unwrap_or_default();
    if cfg!(windows) {
        for key in ["LOCALAPPDATA", "ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(base) = env::var_os(key) {
                let base = PathBuf::from(base);
                for app in [
                    "Microsoft VS Code",
                    "VSCodium",
                    "Cursor",
                    "Notepad++",
                    "Sublime Text",
                    "Vim",
                    "Neovim",
                ] {
                    for dir in [base.join(app), base.join("Programs").join(app)] {
                        paths.push(dir.join("bin"));
                        paths.push(dir.join("resources/app/bin"));
                        paths.push(dir.join("resources/app/codeBin"));
                        paths.push(dir);
                    }
                }
            }
        }
    }
    if cfg!(target_os = "macos") {
        for app in ["Visual Studio Code.app", "VSCodium.app", "Cursor.app"] {
            paths.push(
                PathBuf::from("/Applications")
                    .join(app)
                    .join("Contents/Resources/app/bin"),
            );
        }
    }
    paths
        .into_iter()
        .filter(|path| path.is_absolute())
        .flat_map(|path| commands.iter().map(move |command| path.join(command)))
        .filter(|path| path.is_file())
        .collect()
}

fn editor_family(path: &Path, requested: &'static str) -> &'static str {
    let native = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    for location in [path, native.as_path()] {
        let value = location.to_string_lossy().to_ascii_lowercase();
        if value
            .split(['/', '\\'])
            .any(|part| matches!(part, "cursor" | "cursor.app" | "cursor.exe"))
        {
            return "cursor";
        }
        if value.split(['/', '\\']).any(|part| {
            matches!(
                part,
                "vscodium" | "vscodium.app" | "vscodium.exe" | "codium"
            )
        }) {
            return "codium";
        }
    }
    requested
}

fn compatible_editors() -> Vec<(&'static str, PathBuf)> {
    let mut found = std::collections::BTreeMap::<&str, (bool, PathBuf)>::new();
    for requested in ["code", "codium", "cursor"] {
        for path in editor_candidates(requested) {
            let family = editor_family(&path, requested);
            let preferred = family == requested;
            if !found.contains_key(family) || (preferred && !found[family].0) {
                found.insert(family, (preferred, path));
            }
        }
    }
    let mut seen = BTreeSet::new();
    found
        .into_iter()
        .filter_map(|(family, (_, path))| {
            let identity = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            if seen.insert(identity) {
                Some((family, path))
            } else {
                None
            }
        })
        .collect()
}

fn install_extension(path: &Path, extension: &Path) -> bool {
    // The editor owns its diagnostics. Avoid echoing its English startup warnings into setup.
    let Ok(mut child) = quiet_command(path)
        .arg("--install-extension")
        .arg(extension)
        .arg("--force")
        .stdin(process::Stdio::null())
        .stdout(process::Stdio::null())
        .stderr(process::Stdio::null())
        .spawn()
    else {
        return false;
    };
    let start = std::time::Instant::now();
    while start.elapsed() < std::time::Duration::from_secs(90) {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(100)),
            Err(_) => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    false
}

fn editors(root: &Path, language: Lang) -> Result<(), String> {
    let registry = match extensions::registry(root) {
        Ok(registry) => registry,
        Err(error) => {
            print_detail(language, Msg::ExtensionFail, error);
            return Ok(());
        }
    };
    let found = compatible_editors();
    for (name, path) in &found {
        println!(
            "{}: {name} ({})",
            tr(language, Msg::Detect),
            display_path(path)
        );
        if yes(language, Msg::Editor)? {
            match registry
                .get(*name)
                .filter(|entry| entry.kind == "vsix")
                .ok_or_else(|| "Missing pinned extension".to_owned())
                .and_then(|entry| extensions::download(entry, language))
            {
                Ok(extension) if install_extension(path, &extension) => {
                    println!("{}: {name}", tr(language, Msg::ExtensionOk))
                }
                Ok(extension) => eprintln!(
                    "{}: {name} ({})",
                    tr(language, Msg::ExtensionFail),
                    display_path(&extension)
                ),
                Err(error) => print_detail(language, Msg::ExtensionFail, error),
            }
        } else {
            println!("{}", tr(language, Msg::NoEditor));
        }
    }
    let mut any = !found.is_empty();
    for name in ["vim", "nvim", "subl", "notepad++", "emacs"] {
        if !editor_candidates(name).is_empty() {
            any = true;
            println!("{}: {name}", tr(language, Msg::Detect));
            if affirmative(language, &input(extensions::manual_prompt(language))?) {
                if let Some(entry) = registry.get(name) {
                    match extensions::download(entry, language) {
                        Ok(path) => println!(
                            "{}: {}",
                            extensions::manual_ready(language),
                            display_path(&path)
                        ),
                        Err(error) => print_detail(language, Msg::ExtensionFail, error),
                    }
                }
            } else {
                println!("{}", tr(language, Msg::NoEditor));
            }
        }
    }
    if !editor_candidates("idea").is_empty() {
        println!(
            "{}: idea. {}",
            tr(language, Msg::Detect),
            tr(language, Msg::Unsupported)
        );
    }
    if !any {
        println!("{}", tr(language, Msg::None));
    }
    Ok(())
}

fn run(language: &mut Lang) -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let current = env::current_exe().map_err(|e| e.to_string())?;
    let worker = args.iter().any(|x| x == "--uninstall-worker");
    let removing = worker || current.file_stem().is_some_and(|x| x == "uninstall");
    let noninteractive = args.iter().any(|x| x == "--yes");
    let upgrade = args.iter().any(|x| x == "--upgrade");
    let recover = args.iter().any(|x| x == "--recover");
    let mut root = if removing && !worker {
        location::validate(
            current
                .parent()
                .ok_or("Uninstaller lacks installation directory")?,
        )?
    } else {
        location::default_root()?
    };
    *language =
        update::existing_language(&root).unwrap_or_else(|| locale_index(&os_locale()).unwrap_or(0));
    let mut explicit = None;
    let mut payload_path = None;
    let mut explicit_root = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--yes" | "--no-editor" | "--uninstall-worker" | "--upgrade" | "--recover" => {}
            "--lang" if explicit.is_none() && index + 1 < args.len() => {
                index += 1;
                explicit =
                    Some(locale_index(&args[index]).ok_or(tr(*language, Msg::InvalidLanguage))?);
                *language = explicit.unwrap_or(*language);
            }
            "--dir" if explicit_root.is_none() && index + 1 < args.len() => {
                index += 1;
                explicit_root = Some(location::validate(Path::new(&args[index]))?);
            }
            "--payload" if payload_path.is_none() && index + 1 < args.len() => {
                index += 1;
                payload_path = Some(PathBuf::from(&args[index]));
            }
            _ => return Err(tr(*language, Msg::Usage).into()),
        }
        index += 1;
    }
    if worker && explicit_root.is_none() {
        return Err("Removal worker requires its installation root".into());
    }
    if let Some(path) = &explicit_root {
        if removing && !worker && *path != root {
            return Err("Uninstaller cannot select another installation".into());
        }
        root = path.clone();
        if explicit.is_none() {
            *language = update::existing_language(&root).unwrap_or(*language);
        }
    }
    if (removing && (upgrade || recover)) || (upgrade && recover) {
        return Err(tr(*language, Msg::Usage).into());
    }
    if removing {
        if update::has_lock(&root) {
            return Err(tr(*language, Msg::Busy).into());
        }
        if worker || noninteractive || yes(*language, Msg::Remove)? {
            uninstall(&root, worker, *language)?;
        } else {
            println!("{}", tr(*language, Msg::Cancelled));
        }
        return Ok(());
    }
    if !noninteractive && explicit.is_none() {
        println!("{}", tr(*language, Msg::Title));
        for (i, name) in NAMES.iter().enumerate() {
            println!("{}: {} ({})", i + 1, name, LANGUAGES[i]);
        }
        let choice = input(&format!(
            "{} [{}]:",
            tr(*language, Msg::Language),
            LANGUAGES[*language]
        ))?;
        if !choice.is_empty() {
            *language = choice
                .parse::<usize>()
                .ok()
                .and_then(|x| x.checked_sub(1))
                .filter(|x| *x < LANGUAGES.len())
                .or_else(|| locale_index(&choice))
                .ok_or(tr(*language, Msg::InvalidLanguage))?;
        }
    }
    let lang = *language;
    if !noninteractive
        && explicit_root.is_none()
        && !recover
        && !upgrade
        && io::stdin().is_terminal()
    {
        let value = input(&format!(
            "{} [{}]:",
            location::prompt(lang),
            display_path(&root)
        ))?;
        if !value.is_empty() {
            root = location::validate(Path::new(&value))?;
        }
    }
    println!(
        "INFINITE {} — {}: {}",
        env!("CARGO_PKG_VERSION"),
        tr(lang, Msg::Target),
        display_path(&root)
    );
    if recover {
        if noninteractive || yes(lang, Msg::Recover)? {
            if let Err(error) = update::recover(&root) {
                print_detail(lang, Msg::UpdateFailed, error);
                return Err(tr(lang, Msg::UpdateFailed).into());
            }
            println!("{}", tr(lang, Msg::Recovered));
        } else {
            println!("{}", tr(lang, Msg::Cancelled));
        }
        return Ok(());
    }
    if update::has_lock(&root) {
        return Err(tr(lang, Msg::Busy).into());
    }
    let existing = fs::symlink_metadata(&root).is_ok();
    if existing {
        if update::managed_names(&root).is_err() {
            return Err(tr(lang, Msg::Unmanaged).into());
        }
        println!("{}: {}", tr(lang, Msg::Current), display_path(&root));
        if noninteractive && !upgrade {
            return Err(tr(lang, Msg::RequiresUpgrade).into());
        }
        if !noninteractive && !yes(lang, Msg::Upgrade)? {
            println!("{}", tr(lang, Msg::Cancelled));
            return Ok(());
        }
    } else {
        if upgrade {
            return Err(tr(lang, Msg::NotInstalled).into());
        }
        if !noninteractive && !yes(lang, Msg::Install)? {
            println!("{}", tr(lang, Msg::Cancelled));
            return Ok(());
        }
    }
    let data = fs::read(payload_path.as_ref().unwrap_or(&current)).map_err(|e| e.to_string())?;
    let records = payload(if payload_path.is_some() {
        &data
    } else {
        embedded(&data)?
    })?;
    let progress = infinite::console::Progress::start(tr(
        lang,
        if existing { Msg::Current } else { Msg::Target },
    ));
    if existing {
        if let Err(error) = update::upgrade(&root, &records, lang) {
            progress.finish(false);
            if update::has_lock(&root) {
                eprintln!("{}", tr(lang, Msg::Busy));
            } else {
                eprintln!("{}", tr(lang, Msg::Rollback));
            }
            print_detail(lang, Msg::UpdateFailed, error);
            return Err(tr(lang, Msg::UpdateFailed).into());
        }
    } else {
        if let Err(error) = install_files(&root, &records, lang) {
            progress.finish(false);
            print_detail(lang, Msg::Error, error);
            return Err(tr(lang, Msg::Error).into());
        }
    }
    progress.finish(true);
    if let Err(error) = location::remember(&root) {
        print_detail(lang, Msg::StateFail, error);
    }
    match infinite::state::StatePaths::discover().and_then(|paths| paths.initialize()) {
        Ok(paths) => {
            println!("{}: {}", tr(lang, Msg::State), display_path(&paths.root));
            println!("{}: {}", tr(lang, Msg::Cache), display_path(&paths.cache));
            println!(
                "{}: {}",
                tr(lang, Msg::Dumps),
                display_path(&paths.crashdumps)
            );
        }
        Err(error) => print_detail(lang, Msg::StateFail, error),
    }
    if let Err(error) = configure_path(&root, false, lang) {
        print_detail(lang, Msg::PathFail, error);
    }
    println!(
        "{}",
        tr(lang, if existing { Msg::Upgraded } else { Msg::Done })
    );
    println!("{}", tr(lang, Msg::AlreadyCurrent));
    println!(
        "{}: {}",
        tr(lang, Msg::Terminal),
        display_path(&root.join(if cfg!(windows) {
            "infinite.cmd"
        } else {
            "infinite.sh"
        }))
    );
    if !noninteractive && !args.iter().any(|x| x == "--no-editor") {
        editors(&root, lang)?;
    } else {
        println!("{}", tr(lang, Msg::NoEditor));
    }
    Ok(())
}

// The macOS signed Mach-O launcher prepends an internal --payload FILE
// prefix. It is transport metadata, not a request to enter terminal mode.
fn graphical_args(args: &[String]) -> bool {
    let user_args = if args.first().is_some_and(|arg| arg == "--payload") && args.len() >= 2 {
        &args[2..]
    } else {
        args
    };
    user_args.is_empty()
        || user_args.first().is_some_and(|arg| {
            matches!(
                arg.as_str(),
                "--gui"
                    | "--web-gui"
                    | "--native-smoke"
                    | "--native-describe"
                    | "--gui-uninstall-worker"
            )
        })
}

fn main() {
    let mut language = locale_index(&os_locale()).unwrap_or(0);
    let args: Vec<String> = env::args().skip(1).collect();
    let graphical = graphical_args(&args);
    #[cfg(windows)]
    if !graphical {
        attach_cli_console();
    }
    let result = if graphical {
        gui::run(&args)
    } else {
        run(&mut language)
    };
    if let Err(error) = &result {
        eprintln!("INFINITE — {}: {error}", tr(language, Msg::Error));
        #[cfg(windows)]
        if graphical
            && !GUI_ERROR_SHOWN.load(std::sync::atomic::Ordering::Relaxed)
            && !args.iter().any(|a| {
                matches!(
                    a.as_str(),
                    "--native-smoke" | "--native-describe" | "--no-open" | "--web-gui"
                )
            })
        {
            let language = args
                .windows(2)
                .find(|a| a[0] == "--lang")
                .and_then(|a| locale_index(&a[1]))
                .unwrap_or(language);
            graphical_error(language, error);
        }
    }
    let removing = env::current_exe()
        .is_ok_and(|path| path.file_stem().is_some_and(|name| name == "uninstall"));
    if !graphical
        && !removing
        && io::stdin().is_terminal()
        && !env::args().any(|x| x == "--yes" || x == "--uninstall-worker")
    {
        let _ = input(tr(language, Msg::Close));
    }
    if result.is_err() {
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsafe_names_and_truncated_payload_fail_closed() {
        for name in [
            "../x", "a/../x", "C:/x", "/x", "a\\b", "CON.txt", "name.", "a//b",
        ] {
            assert!(!safe_path(name), "{name}");
        }
        assert!(safe_path("docs/uz/START.md"));
        assert!(payload(MAGIC).is_err());
        assert!(embedded(b"bad").is_err());
    }

    #[test]
    fn macos_launcher_payload_prefix_keeps_graphical_default() {
        let check = |args: &[&str]| {
            graphical_args(&args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>())
        };
        assert!(check(&[]));
        assert!(check(&["--gui", "--no-open"]));
        assert!(check(&["--payload", "/tmp/payload"]));
        assert!(check(&["--payload", "/tmp/payload", "--gui", "--no-open"]));
        assert!(!check(&["--payload", "/tmp/payload", "--yes"]));
        assert!(!check(&["--payload"]));
    }

    #[test]
    fn cursor_alias_is_not_a_second_code_editor() {
        assert_eq!(
            editor_family(
                Path::new(
                    "C:/Users/user/AppData/Local/Programs/cursor/resources/app/codeBin/code.cmd"
                ),
                "code"
            ),
            "cursor"
        );
        assert_eq!(
            editor_family(Path::new("/opt/VSCodium/bin/code"), "code"),
            "codium"
        );
        assert_eq!(editor_family(Path::new("/usr/bin/code"), "code"), "code");
    }

    #[test]
    fn locale_selection_is_exclusive() {
        for (i, lang) in LANGUAGES.iter().enumerate() {
            assert_eq!(locale_index(&format!("{lang}-XX")), Some(i));
            for other in LANGUAGES {
                assert_eq!(
                    selected(&format!("docs/{other}/START.md"), i),
                    other == *lang
                );
            }
        }
        assert_eq!(locale_index("unknown"), None);
    }
}
