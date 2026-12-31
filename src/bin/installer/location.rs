//! Configurable user install roots. The running uninstaller owns its specific
//! root; location persistence is only a convenience, never removal authority.
use super::{unsafe_node, update, MARKER};
use std::{
    env, fs,
    path::{Component, Path, PathBuf},
};

fn pointer() -> Result<PathBuf, String> {
    Ok(infinite::state::StatePaths::discover()?
        .root
        .join("install-location.txt"))
}
pub fn validate(path: &Path) -> Result<PathBuf, String> {
    if !path.is_absolute()
        || path.file_name().is_none()
        || path.components().any(|c| matches!(c, Component::ParentDir))
        || path
            .to_string_lossy()
            .chars()
            .any(|c| c.is_control() || c == ';')
        || unsafe_node(path)
    {
        return Err("Installation destination must be a regular absolute non-root path without traversal or semicolon".into());
    }
    let parent = path.parent().ok_or("installation root has no parent")?;
    // Resolve the closest existing ancestor without creating directories before consent.
    let mut ancestor = parent;
    while !ancestor.exists() {
        ancestor = ancestor
            .parent()
            .ok_or("installation destination has no existing ancestor")?;
    }
    let real = ancestor.canonicalize().map_err(|e| e.to_string())?;
    let tail = path.strip_prefix(ancestor).map_err(|e| e.to_string())?;
    let resolved = real.join(tail);
    if unsafe_node(&resolved) {
        return Err("linked installation destination".into());
    }
    let state = infinite::state::StatePaths::discover()?.root;
    // State and installation cannot be nested: removal/upgrade must preserve mutable data.
    if resolved.starts_with(&state)
        || state.starts_with(&resolved)
        || path.starts_with(&state)
        || state.starts_with(path)
    {
        return Err("Installation and private state must be separate".into());
    }
    Ok(resolved)
}
pub fn default_root() -> Result<PathBuf, String> {
    if let Ok(file) = pointer() {
        if !unsafe_node(&file) && file.is_file() {
            if let Ok(bytes) = infinite::distribution::read_bounded(&file, 8192) {
                if let Ok(text) = String::from_utf8(bytes) {
                    if let Ok(root) = validate(Path::new(text.trim())) {
                        if update::managed_names(&root).is_ok() || update::has_lock(&root) {
                            return Ok(root);
                        }
                    }
                }
            }
        }
    }
    #[cfg(windows)]
    {
        let legacy = PathBuf::from(r"C:\infinite");
        if legacy.join(MARKER).is_file() || update::has_lock(&legacy) {
            return validate(&legacy);
        }
        let local = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?);
        validate(&local.join("Programs/INFINITE"))
    }
    #[cfg(not(windows))]
    {
        let _ = MARKER; // legacy Windows path is not used on Unix
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        validate(&home.join(".local/share/infinite"))
    }
}
pub fn remember(root: &Path) -> Result<(), String> {
    infinite::state::StatePaths::discover()?.initialize()?;
    let file = pointer()?;
    if unsafe_node(&file) || file.exists() && !file.is_file() {
        return Err("unsafe installation location file".into());
    }
    fs::write(
        file,
        root.to_str().ok_or("installation path must be Unicode")?,
    )
    .map_err(|e| e.to_string())
}
pub fn forget(root: &Path) {
    if let Ok(file) = pointer() {
        if let Ok(bytes) = infinite::distribution::read_bounded(&file, 8192) {
            if let Ok(text) = String::from_utf8(bytes) {
                if Path::new(text.trim()) == root {
                    let _ = fs::remove_file(file);
                }
            }
        }
    }
}
pub fn prompt(lang: usize) -> &'static str {
    [
        "Install location (Enter = default)",
        "O‘rnatish manzili (Enter = standart)",
        "Путь установки (Enter = по умолчанию)",
        "安装路径（Enter 使用默认）",
        "Ruta de instalación (Enter = predeterminada)",
        "स्थापना पथ (Enter = डिफ़ॉल्ट)",
        "مسار التثبيت (Enter = الافتراضي)",
        "Chemin d’installation (Entrée = défaut)",
        "Local de instalação (Enter = padrão)",
        "Installationspfad (Enter = Standard)",
        "インストール先（Enter = 既定）",
    ][lang]
}
