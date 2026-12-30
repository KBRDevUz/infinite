use std::{
    collections::BTreeSet,
    env, fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process::{self, Command},
};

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
const CONFIRM: [&str; 11] = [
    "Install INFINITE here? [y/N]",
    "INFINITE shu yerga o‘rnatilsinmi? [y/N]",
    "Установить INFINITE сюда? [y/N]",
    "在此安装 INFINITE？[y/N]",
    "¿Instalar INFINITE aquí? [y/N]",
    "यहाँ INFINITE स्थापित करें? [y/N]",
    "هل تريد تثبيت INFINITE هنا؟ [y/N]",
    "Installer INFINITE ici ? [y/N]",
    "Instalar INFINITE aqui? [y/N]",
    "INFINITE hier installieren? [y/N]",
    "ここに INFINITE をインストールしますか？[y/N]",
];
const EXTENSION: [&str; 11] = [
    "Install the bundled editor extension? [y/N]",
    "Editor uchun kengaytma o‘rnatilsinmi? [y/N]",
    "Установить расширение редактора? [y/N]",
    "安装附带的编辑器扩展？[y/N]",
    "¿Instalar la extensión del editor? [y/N]",
    "संपादक एक्सटेंशन स्थापित करें? [y/N]",
    "هل تريد تثبيت إضافة المحرر؟ [y/N]",
    "Installer l’extension de l’éditeur ? [y/N]",
    "Instalar a extensão do editor? [y/N]",
    "Editor-Erweiterung installieren? [y/N]",
    "エディター拡張機能をインストールしますか？[y/N]",
];
const DONE: [&str; 11] = [
    "Installation complete.",
    "O‘rnatish yakunlandi.",
    "Установка завершена.",
    "安装完成。",
    "Instalación terminada.",
    "स्थापना पूरी हुई।",
    "اكتمل التثبيت.",
    "Installation terminée.",
    "Instalação concluída.",
    "Installation abgeschlossen.",
    "インストールが完了しました。",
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
        if !safe_path(name) || name == MARKER || !seen.insert(name.to_ascii_lowercase()) {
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

fn yes(prompt: &str) -> Result<bool, String> {
    Ok(input(prompt)?.eq_ignore_ascii_case("y"))
}

fn install_root() -> Result<PathBuf, String> {
    if cfg!(windows) {
        Ok(PathBuf::from(r"C:\infinite"))
    } else {
        let home = env::var_os("HOME").ok_or("HOME is not set")?;
        Ok(PathBuf::from(home).join(".local/share/infinite"))
    }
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
            #[cfg(unix)]
            if executable(name) {
                use std::os::unix::fs::PermissionsExt;
                file.set_permissions(fs::Permissions::from_mode(0o755))
                    .map_err(|e| e.to_string())?;
            }
        }
        fs::write(
            root.join(MARKER),
            format!("INFINITE setup 1\n{}\n", names.join("\n")),
        )
        .map_err(|e| e.to_string())
    })();
    if result.is_err() {
        // Never recursively remove unexpected files, even on a failed installation.
        let _ = remove_files(root, &names);
        let _ = fs::remove_dir(root);
    }
    result
}

fn remove_files(root: &Path, names: &[&str]) -> Result<(), String> {
    let mut paths = Vec::new();
    let mut directories = BTreeSet::new();
    for name in names {
        let path = check_path(root, name)?;
        let mut parent = path.parent();
        while let Some(dir) = parent {
            if dir == root {
                break;
            }
            directories.insert(dir.to_path_buf());
            parent = dir.parent();
        }
        paths.push(path);
    }
    for path in paths {
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{}: {error}", path.display())),
        }
    }
    let mut dirs: Vec<_> = directories.into_iter().collect();
    dirs.sort_by_key(|dir| std::cmp::Reverse(dir.components().count()));
    for dir in dirs {
        let _ = fs::remove_dir(dir);
    }
    Ok(())
}

#[cfg(windows)]
fn configure_path(root: &Path, remove: bool) -> Result<(), String> {
    let marker = check_path(root, ".infinite-path-added")?;
    if remove && !marker.is_file() {
        return Ok(());
    }
    let script = if remove {
        "$ErrorActionPreference='Stop'; $p=[Environment]::GetEnvironmentVariable('Path','User'); $a=@($p -split ';' | Where-Object { $_ -and $_ -ine 'C:\\infinite' }); [Environment]::SetEnvironmentVariable('Path',($a -join ';'),'User')"
    } else {
        "$ErrorActionPreference='Stop'; $p=[Environment]::GetEnvironmentVariable('Path','User'); $a=@($p -split ';' | Where-Object { $_ }); if ($a -icontains 'C:\\infinite') { exit 10 }; [Environment]::SetEnvironmentVariable('Path',(($a + 'C:\\infinite') -join ';'),'User')"
    };
    let output = Command::new(
        PathBuf::from(env::var_os("SystemRoot").ok_or("SystemRoot is not set")?)
            .join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
    )
    .args(["-NoProfile", "-NonInteractive", "-Command", script])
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
fn configure_path(root: &Path, remove: bool) -> Result<(), String> {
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
            println!("Existing command preserved: {}", link.display());
        } else {
            std::os::unix::fs::symlink(target, link).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn uninstall(root: &Path, worker: bool) -> Result<(), String> {
    let marker = check_path(root, MARKER)?;
    let content = fs::read_to_string(&marker).map_err(|e| e.to_string())?;
    let mut lines = content.lines();
    if lines.next() != Some("INFINITE setup 1") {
        return Err("Not an INFINITE-managed directory".into());
    }
    let names: Vec<_> = lines.collect();
    if names.len() > 10000 || names.iter().any(|name| !safe_path(name) || *name == MARKER) {
        return Err("Invalid installation manifest".into());
    }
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
            .arg("--uninstall-worker")
            .creation_flags(0x08000000) // CREATE_NO_WINDOW: survive the setup console closing.
            .stdin(process::Stdio::null())
            .stdout(log)
            .stderr(stderr)
            .spawn()
            .map_err(|e| e.to_string())?;
        println!("Uninstall started. Progress log: {}", log_path.display());
        return Ok(());
    }
    #[cfg(not(windows))]
    let _ = worker;
    configure_path(root, true)?;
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
    println!("INFINITE removed. Unmanaged files and projects were preserved.");
    Ok(())
}

fn editor_path(name: &str) -> Option<PathBuf> {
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
                for app in ["Microsoft VS Code", "VSCodium", "Cursor"] {
                    paths.push(base.join(app).join("bin"));
                    paths.push(base.join("Programs").join(app).join("bin"));
                }
                for app in ["Notepad++", "Sublime Text", "Vim", "Neovim"] {
                    paths.push(base.join(app));
                    paths.push(base.join(app).join("bin"));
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
        .find(|path| path.is_file())
}

fn editors(root: &Path, language: usize) -> Result<(), String> {
    let extension = root.join("editors/infinite-language.vsix");
    let mut found = false;
    for name in ["code", "codium", "cursor"] {
        if let Some(path) = editor_path(name) {
            found = true;
            println!("Detected editor: {name} ({})", path.display());
            if extension.is_file() && yes(EXTENSION[language])? {
                match Command::new(path).arg("--install-extension").arg(&extension).status() {
                    Ok(status) if status.success() => println!("Extension installed: {name}"),
                    _ => eprintln!("Extension installation failed: {name}. Install the VSIX manually if desired."),
                }
            }
        }
    }
    for name in ["vim", "nvim", "subl", "notepad++", "idea"] {
        if editor_path(name).is_some() {
            println!("Detected {name}: no bundled compatible extension; skipped.");
        }
    }
    if !found {
        println!("No compatible editor detected; extension installation is not required.");
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let current = env::current_exe().map_err(|e| e.to_string())?;
    let worker = args.iter().any(|x| x == "--uninstall-worker");
    let removing = worker || current.file_stem().is_some_and(|x| x == "uninstall");
    let noninteractive = args.iter().any(|x| x == "--yes");
    let mut explicit = None;
    let mut payload_path = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--yes" | "--no-editor" | "--uninstall-worker" => {}
            "--lang" if explicit.is_none() && index + 1 < args.len() => {
                index += 1;
                explicit =
                    Some(locale_index(&args[index]).ok_or("Unsupported documentation language")?);
            }
            "--payload" if payload_path.is_none() && index + 1 < args.len() => {
                index += 1;
                payload_path = Some(PathBuf::from(&args[index]));
            }
            _ => return Err("Usage: setup [--lang CODE] [--yes] [--no-editor]".into()),
        }
        index += 1;
    }
    let root = install_root()?;
    if removing {
        if worker || noninteractive || yes("Uninstall INFINITE? [y/N]")? {
            uninstall(&root, worker)?;
        }
        return Ok(());
    }
    let mut language = explicit.unwrap_or_else(|| locale_index(&os_locale()).unwrap_or(0));
    if !noninteractive && explicit.is_none() {
        println!("INFINITE setup — language / til / язык");
        for (index, name) in NAMES.iter().enumerate() {
            println!("{}: {} ({})", index + 1, name, LANGUAGES[index]);
        }
        let choice = input(&format!("Language [{}]:", LANGUAGES[language]))?;
        if !choice.is_empty() {
            language = choice
                .parse::<usize>()
                .ok()
                .and_then(|x| x.checked_sub(1))
                .filter(|x| *x < LANGUAGES.len())
                .or_else(|| locale_index(&choice))
                .ok_or("Unsupported language")?;
        }
    }
    println!(
        "INFINITE {} -> {}",
        env!("CARGO_PKG_VERSION"),
        root.display()
    );
    if !noninteractive && !yes(CONFIRM[language])? {
        return Ok(());
    }
    let data = fs::read(payload_path.as_ref().unwrap_or(&current)).map_err(|e| e.to_string())?;
    let records = payload(if payload_path.is_some() {
        &data
    } else {
        embedded(&data)?
    })?;
    install_files(&root, &records, language)?;
    match infinite::state::StatePaths::discover().and_then(|paths| paths.initialize()) {
        Ok(paths) => print!("{}", paths.describe()),
        Err(error) => {
            eprintln!("Could not initialize private cache and crash directories: {error}")
        }
    }
    if let Err(error) = configure_path(&root, false) {
        eprintln!("PATH registration failed: {error}. Use the installed terminal launcher.");
    }
    println!("{}", DONE[language]);
    println!(
        "Terminal: {}",
        root.join(if cfg!(windows) {
            "infinite.cmd"
        } else {
            "infinite.sh"
        })
        .display()
    );
    if !noninteractive && !args.iter().any(|x| x == "--no-editor") {
        editors(&root, language)?;
    }
    Ok(())
}

fn main() {
    let result = run();
    if let Err(error) = &result {
        eprintln!("INFINITE: {error}");
    }
    let removing = env::current_exe()
        .is_ok_and(|path| path.file_stem().is_some_and(|name| name == "uninstall"));
    if !removing
        && io::stdin().is_terminal()
        && !env::args().any(|x| x == "--yes" || x == "--uninstall-worker")
    {
        let _ = input("Press Enter to close.");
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
