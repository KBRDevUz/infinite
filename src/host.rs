//! Explicit host capabilities. Ordinary INFINITE programs never get file or native-library access.
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};

const MAX_TEXT: usize = 1_048_576;

/// Explicit bounded file capability for a trusted local directory. This is not a sandbox
/// against a concurrent process that can replace files or directory entries.
pub struct Files {
    root: PathBuf,
}

impl Files {
    pub fn new(root: &Path) -> Result<Self, String> {
        let root = root.canonicalize().map_err(|e| e.to_string())?;
        if !root.is_dir() {
            return Err("file capability root must be a directory".into());
        }
        Ok(Self { root })
    }

    fn resolve(&self, relative: &Path) -> Result<PathBuf, String> {
        if relative.as_os_str().is_empty()
            || !relative
                .components()
                .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Err("only relative paths without parent traversal are allowed".into());
        }
        let path = self
            .root
            .join(relative)
            .canonicalize()
            .map_err(|e| e.to_string())?;
        if !path.starts_with(&self.root) {
            return Err("path escapes file capability root".into());
        }
        Ok(path)
    }

    fn new_child(&self, relative: &Path) -> Result<PathBuf, String> {
        if !relative
            .components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Err("only relative paths without parent traversal are allowed".into());
        }
        let name = relative
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("missing new child name")?;
        let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
        if name.is_empty()
            || name.len() > 128
            || name.ends_with('.')
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
            || matches!(
                stem.as_str(),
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
        {
            return Err("new file or directory requires a portable name".into());
        }
        let relative_parent = relative
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let parent = self.resolve(relative_parent)?;
        if !parent.is_dir() {
            return Err("parent must be an existing directory".into());
        }
        Ok(parent.join(name))
    }

    /// Create a new bounded UTF-8 file. Existing files and symbolic links are
    /// never opened for modification. An I/O failure may leave a partial new file.
    pub fn create_text(&self, relative: &Path, text: &str) -> Result<(), String> {
        if text.len() > MAX_TEXT {
            return Err("file output limit exceeded".into());
        }
        let path = self.new_child(relative)?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        file.write_all(text.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|e| e.to_string())
    }

    pub fn create_directory(&self, relative: &Path) -> Result<(), String> {
        fs::create_dir(self.new_child(relative)?).map_err(|e| e.to_string())
    }

    pub fn read(&self, relative: &Path, mode: &str) -> Result<String, String> {
        let path = self.resolve(relative)?;
        if mode == "stat" {
            let metadata = fs::metadata(path).map_err(|e| e.to_string())?;
            if metadata.is_file() {
                return Ok(format!(r#"{{"type":"file","bytes":{}}}"#, metadata.len()));
            }
            if metadata.is_dir() {
                return Ok(r#"{"type":"directory"}"#.into());
            }
            return Err("only regular files or directories are supported".into());
        }
        if mode == "list" {
            let mut names = Vec::new();
            for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
                if names.len() == 1024 {
                    return Err("directory entry limit exceeded".into());
                }
                let entry = entry.map_err(|e| e.to_string())?;
                let name = entry
                    .file_name()
                    .into_string()
                    .map_err(|_| "non-UTF8 file name")?;
                names.push(name);
            }
            names.sort();
            let names = names
                .iter()
                .map(|name| crate::web::json_quote(name))
                .collect::<Result<Vec<_>, _>>()?;
            let json = format!("[{}]", names.join(","));
            if json.len() > MAX_TEXT {
                return Err("directory output limit exceeded".into());
            }
            return Ok(json);
        }
        let limit = match mode {
            "text" => MAX_TEXT,
            "hex" => MAX_TEXT / 2,
            _ => return Err("file mode must be list, text, hex, or stat".into()),
        };
        if !path.is_file() {
            return Err("only regular files may be read".into());
        }
        let mut bytes = Vec::new();
        File::open(path)
            .map_err(|e| e.to_string())?
            .take((limit + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > limit {
            return Err("file input limit exceeded".into());
        }
        if mode == "text" {
            String::from_utf8(bytes).map_err(|_| "file is not UTF-8; use hex mode".into())
        } else {
            const HEX: &[u8] = b"0123456789abcdef";
            let mut hex = String::with_capacity(bytes.len() * 2);
            for byte in bytes {
                hex.push(char::from(HEX[usize::from(byte >> 4)]));
                hex.push(char::from(HEX[usize::from(byte & 15)]));
            }
            Ok(hex)
        }
    }
}
