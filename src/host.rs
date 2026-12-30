//! Explicit host capabilities. Ordinary INFINITE programs never get file or native-library access.
use std::{
    fs::{self, File},
    io::Read,
    path::{Component, Path, PathBuf},
};

const MAX_TEXT: usize = 1_048_576;

/// Read-only capability for a trusted local directory. This is not a sandbox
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

    pub fn read(&self, relative: &Path, mode: &str) -> Result<String, String> {
        let path = self.resolve(relative)?;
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
            _ => return Err("file mode must be list, text, or hex".into()),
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
