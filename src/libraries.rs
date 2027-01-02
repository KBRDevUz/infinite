//! Only a version catalog is compiled into desktop tools. Imports never fetch.
use crate::digest::sha256;
use crate::packages::{download_leaf, verify_hash, Registry, RegistryEntry};
use crate::state::{self, StatePaths};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const PACKAGES: &str = include_str!("../registry/index.tsv");
const EXTENSIONS: &str = include_str!("../registry/stdlib.tsv");
const BASE: &str = "https://kbrdevuz.github.io/infinite/packages";
const LIMIT: usize = 1_048_576 + 65_536 + 4096;

fn alias(name: &str) -> &str {
    name.strip_prefix("ext_").unwrap_or(name)
}

fn catalog(name: &str) -> Result<RegistryEntry, String> {
    let mut rows = PACKAGES.lines().chain(EXTENSIONS.lines());
    let line = rows
        .find(|line| {
            line.split_once('\t')
                .is_some_and(|(id, _)| alias(id) == name)
        })
        .ok_or_else(|| format!("Unknown library {name}. Run inf lib list"))?;
    parse_row(line, name)
}

fn parse_row(line: &str, name: &str) -> Result<RegistryEntry, String> {
    let text = format!("INFINITE-REGISTRY 1\n{line}\n");
    let index = Registry::parse(&text, &sha256(text.as_bytes()))?;
    let mut fields = line.split('\t');
    let id = fields.next().ok_or("Missing library name")?;
    let version = fields.next().ok_or("Missing library version")?;
    let entry = index.get(id, version).ok_or("Invalid library row")?;
    if alias(id) != name || entry.url != format!("{BASE}/{id}/{version}") {
        return Err("Unexpected library identity or host".into());
    }
    Ok(entry.clone())
}

fn location(name: &str) -> Result<PathBuf, String> {
    let root = StatePaths::discover()?.initialize()?.root.join("libraries");
    state::ensure_directory(&root)?;
    Ok(root.join(format!("{name}.inf-lib")))
}

struct Library {
    pin: RegistryEntry,
    manifest: String,
    code: String,
}

impl Library {
    fn checked(pin: RegistryEntry, manifest: String, code: String) -> Result<Self, String> {
        if manifest.len() > 65_536 || code.len() > 1_048_576 {
            return Err("Library exceeds source or manifest limit".into());
        }
        verify_hash(manifest.as_bytes(), &pin.manifest_hash)?;
        verify_hash(code.as_bytes(), &pin.source_hash)?;
        let info = crate::project::parse_manifest(&manifest)?;
        if info.name != pin.name
            || info.version != pin.version
            || !info.library
            || !info.dependencies.is_empty()
            || info.entry != "src/lib.infy"
        {
            return Err("Invalid library manifest".into());
        }
        Ok(Self {
            pin,
            manifest,
            code,
        })
    }

    // Stage manifest and source in one file so readers never see a partial update.
    fn save(&self, path: &Path) -> Result<(), String> {
        let tmp = path.with_extension(format!("pending-{}", state::token()));
        let mut file = state::open_new(&tmp)?;
        let p = &self.pin;
        let result = (|| -> std::io::Result<()> {
            writeln!(
                file,
                "{}\t{}\t{}\t{}\t{}",
                p.name, p.version, p.url, p.manifest_hash, p.source_hash
            )?;
            writeln!(file, "{}", self.manifest.len())?;
            file.write_all(self.manifest.as_bytes())?;
            file.write_all(self.code.as_bytes())?;
            file.sync_all()?;
            drop(file);
            fs::rename(&tmp, path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result.map_err(|e| e.to_string())
    }

    fn read(name: &str, path: &Path) -> Result<Self, String> {
        let bytes = state::read_limited(path, LIMIT)?;
        let data = String::from_utf8(bytes).map_err(|e| e.to_string())?;
        let (row, data) = data.split_once('\n').ok_or("Missing library pin")?;
        let pin = parse_row(row, name)?;
        let shipped = catalog(name)?;
        if pin.version == shipped.version && pin != shipped {
            return Err("Library differs from the shipped version pin".into());
        }
        let (size, body) = data.split_once('\n').ok_or("Missing manifest size")?;
        let length = size.parse::<usize>().map_err(|e| e.to_string())?;
        let (manifest, code) = body.split_at_checked(length).ok_or("Bad manifest size")?;
        Self::checked(pin, manifest.into(), code.into())
    }
}

fn installed(name: &str) -> Result<Library, String> {
    let expected = catalog(name)?;
    let path = location(name)?;
    if state::real_file(&path)?.is_some() {
        return Library::read(name, &path);
    }
    // A developer checkout may test pinned sources offline. Release builds do
    // not contain a source tree or probe the working directory for imports.
    #[cfg(debug_assertions)]
    if std::env::var_os("INFINITE_STATE_DIR").is_none() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = root.join("packages").join(name);
        let read = |p| fs::read_to_string(p).map(|s| s.replace("\r\n", "\n"));
        let code = if expected.name.starts_with("ext_") {
            root.join("stdlib").join(format!("{name}.infy"))
        } else if name == "uilibx" {
            root.join("uilibs/native-kit/src/lib.infy")
        } else {
            dir.join("src/lib.infy")
        };
        let code = read(code).map_err(|e| e.to_string())?;
        let manifest = if expected.name.starts_with("ext_") {
            format!(
                "[package]\nname = \"{}\"\nversion = \"{}\"\nkind = \"lib\"\nentry = \"src/lib.infy\"\n",
                expected.name, expected.version
            )
        } else if name == "uilibx" {
            read(root.join("uilibs/native-kit/inf.toml")).map_err(|e| e.to_string())?
        } else {
            read(dir.join("inf.toml")).map_err(|e| e.to_string())?
        };
        return Library::checked(expected, manifest, code);
    }
    Err(format!(
        "Library {name} {} is not installed. Run inf lib install {name}",
        expected.version
    ))
}

pub(crate) fn source(name: &str) -> Result<String, String> {
    Ok(installed(name)?.code)
}

pub(crate) fn attach(root: &Path, name: &str) -> Result<(), String> {
    let lib = installed(name)?;
    verify_hash(lib.manifest.as_bytes(), &lib.pin.manifest_hash)?;
    crate::project::install_library(root, name, &lib.manifest, &lib.code)
}

fn version(s: &str) -> Vec<u32> {
    s.split('.').filter_map(|part| part.parse().ok()).collect()
}

fn transfer(name: &str, update: bool, next: Option<(&str, &str)>) -> Result<String, String> {
    let mut pin = catalog(name)?;
    let path = location(name)?;
    if let Some((requested, digest)) = next {
        let file = if pin.name.starts_with("ext_") || name == "uilibx" {
            "stdlib.tsv"
        } else {
            "index.tsv"
        };
        let index = Registry::load(&format!("{BASE}/{file}"), digest)?;
        let shipped = pin.clone();
        pin = index
            .get(&pin.name, requested)
            .ok_or("Version absent from pinned Pages catalog")?
            .clone();
        if version(&pin.version) < version(&shipped.version)
            || (pin.version == shipped.version && pin != shipped)
        {
            return Err("Catalog attempts to downgrade or replace an immutable version".into());
        }
        if pin.url != format!("{BASE}/{}/{requested}", pin.name) {
            return Err("Unexpected package origin".into());
        }
    }
    if state::real_file(&path)?.is_some() {
        match Library::read(name, &path) {
            Ok(old) if old.pin == pin => return Ok(format!("{name}\t{}\tcurrent\n", pin.version)),
            Ok(old) if version(&old.pin.version) >= version(&pin.version) => {
                return Err("Refusing a downgrade or replacement of an immutable version".into())
            }
            _ if !update => return Err(format!("Run inf lib update {name}")),
            _ => {}
        }
    }
    let (manifest, code) = download_leaf(
        &pin.url,
        &pin.manifest_hash,
        &pin.source_hash,
        Some((&pin.name, &pin.version)),
    )?;
    let lib = Library::checked(pin, manifest, code)?;
    crate::parser::parse_with_record_base(&lib.code, 0).map_err(|e| e.to_string())?;
    lib.save(&path)?;
    Ok(format!("{name}\t{}\tinstalled\n", lib.pin.version))
}

// Inspect headers only. No user program runs during dependency resolution.
fn resolve(file: &str, install: bool) -> Result<String, String> {
    let bytes = state::read_limited(Path::new(file), 1_048_576)?;
    let source = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    let mut tokens = crate::lexer::lex(&source).map_err(|e| e.to_string())?;
    let imports = crate::parser::imports(&mut tokens).map_err(|e| e.to_string())?;
    let mut pending = Vec::new();
    let mut out = String::new();
    // Validate every name and existing snapshot before the first download.
    for name in imports.into_keys() {
        let pin = catalog(&name)?;
        let path = location(&name)?;
        if state::real_file(&path)?.is_some() {
            let lib = Library::read(&name, &path)?;
            out.push_str(&format!("{name}\t{}\tinstalled\n", lib.pin.version));
        } else if install {
            pending.push(name);
        } else {
            out.push_str(&format!("{name}\t{}\tmissing\n", pin.version));
        }
    }
    for name in pending {
        out.push_str(&transfer(&name, false, None)?);
    }
    Ok(out)
}

pub fn command(args: &[String]) -> Result<String, String> {
    match args {
        [cmd, file] if cmd == "deps" || cmd == "sync" => resolve(file, cmd == "sync"),
        [cmd] if cmd == "list" => {
            let mut out = String::new();
            for row in PACKAGES.lines().chain(EXTENSIONS.lines()) {
                if let Some((id, _)) = row.split_once('\t') {
                    let name = alias(id);
                    let pin = catalog(name)?;
                    let path = location(name)?;
                    let status = if state::real_file(&path)?.is_none() {
                        "-".into()
                    } else {
                        Library::read(name, &path)
                            .map(|x| x.pin.version)
                            .unwrap_or_else(|_| "invalid".into())
                    };
                    out.push_str(&format!("{name}\t{}\t{status}\n", pin.version));
                }
            }
            Ok(out)
        }
        [cmd, name] if cmd == "verify" => {
            catalog(name)?;
            let lib = Library::read(name, &location(name)?)?;
            Ok(format!("{name}\t{}\tverified\n", lib.pin.version))
        }
        [cmd, name] if cmd == "install" || cmd == "update" => transfer(name, cmd == "update", None),
        [cmd, name, v, sha] if cmd == "update" => transfer(name, true, Some((v, sha))),
        _ => Err(concat!(
            "usage: inf lib list | deps FILE | sync FILE | install NAME | ",
            "verify NAME | update NAME [VERSION INDEX_SHA256]"
        )
        .into()),
    }
}
