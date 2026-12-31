//! Offline, bounded local package graph and strict manifest subset.
//! No package registry, network access, build scripts or arbitrary TOML.
use crate::{
    ast::{Diagnostic, Expr, ExprKind, Function, Program, Stmt, StmtKind},
    digest::sha256,
    ir, parser, stdlib,
};
use std::{
    collections::{BTreeMap, HashSet},
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

const MAX_MANIFEST: usize = 64 * 1024;
const MAX_SOURCE: usize = 1_048_576;
const MAX_TOTAL: usize = 5_000_000;
const MAX_PACKAGES: usize = 64;
const LOCK_HEADER: &str = "INFINITE-LOCK 1\n";
static TEMP: AtomicU64 = AtomicU64::new(0);
type PResult<T> = std::result::Result<T, String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    pub entry: String,
    pub library: bool,
    pub dependencies: BTreeMap<String, String>,
}
pub(crate) fn ident(s: &str) -> bool {
    let mut chars = s.bytes();
    let first = chars.next();
    s.len() <= 64
        && first.is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
pub(crate) fn semver(s: &str) -> bool {
    let parts: Vec<_> = s.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| {
            !p.is_empty()
                && (p.len() == 1 || !p.starts_with('0'))
                && p.bytes().all(|b| b.is_ascii_digit())
                && p.parse::<u32>().is_ok()
        })
}
pub(crate) fn portable_path(s: &str) -> bool {
    // Strict UTF-8 portable relative paths, no dot components or Windows device/stream syntax.
    !s.is_empty()
        && s.len() <= 256
        && s.split('/').all(|p| {
            !p.is_empty()
                && p != "."
                && p != ".."
                && !p.ends_with('.')
                && !p.ends_with(' ')
                && p.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
                && !matches!(
                    p.split('.').next().unwrap().to_ascii_uppercase().as_str(),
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
pub(crate) fn reserved_alias(s: &str) -> bool {
    matches!(
        s,
        "fn" | "let"
            | "mut"
            | "move"
            | "return"
            | "if"
            | "else"
            | "while"
            | "print"
            | "true"
            | "false"
            | "main"
            | "array"
            | "try"
            | "catch"
            | "throw"
            | "class"
            | "record"
    ) || stdlib::BUILTINS
        .iter()
        .any(|b| b.name.split('.').next() == Some(s))
}
/// Parse the documented subset: two tables, quoted plain ASCII values,
/// bare keys, whole-line comments, no escapes or inline tables.
pub fn parse_manifest(text: &str) -> PResult<Manifest> {
    if text.len() > MAX_MANIFEST {
        return Err("manifest size limit exceeded".into());
    }
    let mut package = BTreeMap::new();
    let mut dependencies = BTreeMap::new();
    let mut section = "";
    let mut tables = HashSet::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        let err = |message: &str| format!("manifest line {}: {message}", index + 1);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            section = match line {
                "[package]" => "package",
                "[dependencies]" => "dependencies",
                _ => return Err(err("unknown table")),
            };
            if !tables.insert(section) {
                return Err(err("duplicate table"));
            }
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| err("expected key = \"value\""))?;
        let key = key.trim();
        let value = value
            .trim()
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .ok_or_else(|| err("expected quoted string"))?;
        if !ident(key)
            || value
                .bytes()
                .any(|c| !c.is_ascii_graphic() || c == b'"' || c == b'\\')
        {
            return Err(err("invalid key or string"));
        }
        let map = match section {
            "package" => &mut package,
            "dependencies" => &mut dependencies,
            _ => return Err(err("key outside table")),
        };
        if map.insert(key.to_owned(), value.to_owned()).is_some() {
            return Err(err("duplicate key"));
        }
    }
    let name = package.remove("name").ok_or("missing package.name")?;
    let version = package.remove("version").ok_or("missing package.version")?;
    let library = match package.remove("kind").as_deref() {
        None | Some("bin") => false,
        Some("lib") => true,
        _ => return Err("kind must be bin or lib".into()),
    };
    let entry = package.remove("entry").unwrap_or_else(|| {
        if library {
            "src/lib.infy".into()
        } else {
            "src/main.infy".into()
        }
    });
    if !package.is_empty() {
        return Err("unknown package key".into());
    }
    if !ident(&name) || reserved_alias(&name) {
        return Err("invalid or reserved package name".into());
    }
    if !semver(&version) {
        return Err("version must be numeric major.minor.patch".into());
    }
    if !portable_path(&entry) || !crate::source::is_source(Path::new(&entry)) {
        return Err("invalid package entry path; source must use .infy or .infinite".into());
    }
    for (alias, path) in &dependencies {
        if reserved_alias(alias) || !portable_path(path) {
            return Err(format!("invalid dependency '{alias}'"));
        }
    }
    Ok(Manifest {
        name,
        version,
        entry,
        library,
        dependencies,
    })
}

fn read_bounded(path: &Path, max: usize) -> PResult<String> {
    if !path.is_file() {
        return Err(format!("not a regular file: {}", path.display()));
    }
    let file = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut buf = Vec::new();
    file.take(max as u64 + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if buf.len() > max {
        return Err(format!("file size limit exceeded: {}", path.display()));
    }
    String::from_utf8(buf).map_err(|_| format!("not UTF-8: {}", path.display()))
}
fn inside(root: &Path, path: &Path) -> PResult<PathBuf> {
    let resolved = path
        .canonicalize()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if !resolved.starts_with(root) {
        return Err(format!("path escapes package: {}", path.display()));
    }
    Ok(resolved)
}
struct Mapping {
    first: usize,
    last: usize,
    path: PathBuf,
}
struct Graph {
    program: Program,
    maps: Vec<Mapping>,
    lock: String,
    bytes: usize,
    next_line: usize,
    seen: HashSet<PathBuf>,
    files: Vec<(PathBuf, String)>,
}

fn shift_expr(
    expr: &mut Expr,
    offset: usize,
    prefix: &str,
    aliases: &BTreeMap<String, String>,
) -> PResult<()> {
    expr.span.line += offset;
    match &mut expr.kind {
        ExprKind::Call(name, args) | ExprKind::GenericCall(name, _, args) => {
            for arg in args {
                shift_expr(arg, offset, prefix, aliases)?;
            }
            if let Some((alias, fun)) = name.split_once('.') {
                if stdlib::resolve(name).is_none() && crate::ast::ArrayOp::lookup(name).is_none() {
                    if !aliases.contains_key(alias) || !ident(fun) {
                        return Err(format!("unresolved dependency call '{name}'"));
                    }
                    *name = format!("{prefix}{name}");
                }
            } else {
                *name = format!("{prefix}{name}");
            }
        }
        ExprKind::Neg(x) | ExprKind::Not(x) | ExprKind::Member(x, _) => {
            shift_expr(x, offset, prefix, aliases)?
        }
        ExprKind::IndexSet(a, b, c) => {
            shift_expr(a, offset, prefix, aliases)?;
            shift_expr(b, offset, prefix, aliases)?;
            shift_expr(c, offset, prefix, aliases)?;
        }
        ExprKind::Binary(a, _, b)
        | ExprKind::Index(a, b)
        | ExprKind::Recover(a, _, b)
        | ExprKind::MemberSet(a, _, b) => {
            shift_expr(a, offset, prefix, aliases)?;
            shift_expr(b, offset, prefix, aliases)?;
        }
        ExprKind::List(xs) | ExprKind::RecordNew(_, xs) => {
            for x in xs {
                shift_expr(x, offset, prefix, aliases)?;
            }
        }
        _ => {}
    }
    Ok(())
}
fn shift_block(
    body: &mut [Stmt],
    offset: usize,
    prefix: &str,
    aliases: &BTreeMap<String, String>,
) -> PResult<()> {
    for stmt in body {
        stmt.span.line += offset;
        match &mut stmt.kind {
            StmtKind::Let(_, _, _, x)
            | StmtKind::Assign(_, x)
            | StmtKind::Print(x)
            | StmtKind::Throw(x)
            | StmtKind::Expr(x) => shift_expr(x, offset, prefix, aliases)?,
            StmtKind::Return(Some(x)) => shift_expr(x, offset, prefix, aliases)?,
            StmtKind::Return(None) => {}
            StmtKind::If(x, a, b) => {
                shift_expr(x, offset, prefix, aliases)?;
                shift_block(a, offset, prefix, aliases)?;
                shift_block(b, offset, prefix, aliases)?;
            }
            StmtKind::While(x, b) => {
                shift_expr(x, offset, prefix, aliases)?;
                shift_block(b, offset, prefix, aliases)?;
            }
        }
    }
    Ok(())
}
impl Graph {
    fn visit(
        &mut self,
        root: &Path,
        relative: &Path,
        prefix: &str,
        depth: usize,
    ) -> PResult<Manifest> {
        if depth > 8 || self.seen.len() >= MAX_PACKAGES {
            return Err("package graph limit exceeded".into());
        }
        if !self.seen.insert(root.to_path_buf()) {
            return Err("duplicate or cyclic package path".into());
        }
        let manifest_path = inside(root, &root.join("inf.toml"))?;
        let raw = read_bounded(&manifest_path, MAX_MANIFEST)?;
        let manifest =
            parse_manifest(&raw).map_err(|e| format!("{}: {e}", manifest_path.display()))?;
        if manifest.library == prefix.is_empty() {
            return Err("root must be bin; dependencies must be lib".into());
        }
        let entry = inside(root, &root.join(&manifest.entry))?;
        let source = read_bounded(&entry, MAX_SOURCE)?;
        self.bytes += raw.len() + source.len();
        if self.bytes > MAX_TOTAL {
            return Err("project source exceeds 5 MB; use Rust for large applications".into());
        }
        let mut parsed = parser::parse_with_record_base(&source, self.program.records.len() as u32)
            .map_err(|e| format!("{}:{e}", entry.display()))?;
        if parsed.functions.is_empty() {
            return Err(format!("empty package source: {}", entry.display()));
        }
        if manifest.library && parsed.functions.iter().any(|f| f.name == "main") {
            return Err("dependency library cannot define main".into());
        }
        // Global source positions are disjoint. Project diagnostics remap to
        // the original source file; native errors report linked line positions.
        let offset = self.next_line - 1;
        let last = self.next_line + source.lines().count().max(1);
        self.maps.push(Mapping {
            first: self.next_line,
            last,
            path: entry.clone(),
        });
        self.next_line = last + 1;
        for Function {
            name, span, body, ..
        } in &mut parsed.functions
        {
            *name = format!("{prefix}{name}");
            span.line += offset;
            shift_block(body, offset, prefix, &manifest.dependencies)
                .map_err(|e| format!("{}: {e}", entry.display()))?;
        }
        for record in &mut parsed.records {
            record.name = format!("{prefix}{}", record.name);
        }
        self.program.records.extend(parsed.records);
        self.program.functions.extend(parsed.functions);
        if self.program.functions.len() > 512 || self.program.records.len() > 128 {
            return Err("project function limit exceeded".into());
        }
        use std::fmt::Write as _;
        if prefix.is_empty() {
            writeln!(
                self.lock,
                "root {} {} {}",
                manifest.name,
                manifest.version,
                sha256(raw.as_bytes())
            )
            .unwrap();
        } else {
            writeln!(
                self.lock,
                "package {} {} {} {} {}",
                prefix.trim_end_matches('.'),
                manifest.name,
                manifest.version,
                sha256(raw.as_bytes()),
                sha256(source.as_bytes())
            )
            .unwrap();
        }
        self.files.push((relative.join("inf.toml"), raw));
        self.files.push((relative.join(&manifest.entry), source));
        for (alias, path) in &manifest.dependencies {
            let child = inside(root, &root.join(path))?;
            if child == root || !child.is_dir() {
                return Err("dependency must be a child package directory".into());
            }
            self.visit(
                &child,
                &relative.join(path),
                &format!("{prefix}{alias}."),
                depth + 1,
            )?;
        }
        Ok(manifest)
    }
}

pub struct Project {
    pub manifest: Manifest,
    root: PathBuf,
    program: Program,
    maps: Vec<Mapping>,
    lock: String,
    files: Vec<(PathBuf, String)>,
}
impl Project {
    fn unlocked(path: &Path) -> PResult<Self> {
        // Accept project folder or the actual inf.toml file.
        let dir = if path.file_name().and_then(|x| x.to_str()) == Some("inf.toml") {
            path.parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new("."))
        } else {
            path
        };
        let root = dir
            .canonicalize()
            .map_err(|e| format!("{}: {e}", dir.display()))?;
        if !root.is_dir() {
            return Err("expected project directory".into());
        }
        let mut graph = Graph {
            program: Program::default(),
            maps: Vec::new(),
            lock: LOCK_HEADER.into(),
            bytes: 0,
            next_line: 1,
            seen: HashSet::new(),
            files: Vec::new(),
        };
        let manifest = graph.visit(&root, Path::new(""), "", 0)?;
        let mut project = Self {
            manifest,
            root,
            program: graph.program,
            maps: graph.maps,
            lock: graph.lock,
            files: graph.files,
        };
        project.program =
            crate::monomorphize::expand(&project.program).map_err(|e| project.diagnostic(e))?;
        project.check()?;
        Ok(project)
    }
    pub fn load(path: &Path) -> PResult<Self> {
        let project = Self::unlocked(path)?;
        let lock = project.root.join("inf.lock");
        match fs::symlink_metadata(&lock) {
            Ok(meta) => {
                if !meta.file_type().is_file() {
                    return Err("lockfile is not a regular file".into());
                }
                let actual = read_bounded(&lock, MAX_MANIFEST)?;
                if actual != project.lock {
                    return Err("stale inf.lock; run inf lock explicitly".into());
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if !project.manifest.dependencies.is_empty() {
                    return Err("missing inf.lock; run inf lock".into());
                }
            }
            Err(e) => return Err(format!("read lockfile: {e}")),
        }
        Ok(project)
    }
    fn diagnostic(&self, mut error: Diagnostic) -> String {
        if let Some(m) = self
            .maps
            .iter()
            .find(|m| error.span.line >= m.first && error.span.line <= m.last)
        {
            error.span.line -= m.first - 1;
            format!("{}:{error}", m.path.display())
        } else {
            error.to_string()
        }
    }
    pub fn check(&self) -> PResult<()> {
        crate::checker::check(&self.program).map_err(|e| self.diagnostic(e))
    }
    pub fn run(&self) -> PResult<String> {
        self.check()?;
        crate::runtime::execute(&self.program).map_err(|e| self.diagnostic(e))
    }
    pub fn ir(&self) -> PResult<ir::Module> {
        ir::compile_program(&self.program).map_err(|e| self.diagnostic(e))
    }
    pub fn run_vm(&self, optimize: bool) -> PResult<String> {
        let m = self.ir()?;
        let m = if optimize {
            crate::optimizer::optimize(&m)
                .map_err(|e| self.diagnostic(e))?
                .0
        } else {
            m
        };
        crate::vm::execute(&m).map_err(|e| self.diagnostic(e))
    }
    pub fn emit(&self) -> PResult<String> {
        crate::native::emit(&self.ir()?).map_err(|e| self.diagnostic(e))
    }
    pub fn build(&self, output: &Path) -> PResult<()> {
        crate::native::build_module(&self.ir()?, output)
    }
    /// Exact checked manifest/source bytes, with the computed dependency lock.
    /// Paths are relative to the declared package hierarchy; no undeclared files.
    pub fn snapshot(&self) -> impl Iterator<Item = (&Path, &str)> {
        self.files
            .iter()
            .map(|(path, text)| (path.as_path(), text.as_str()))
            .chain(std::iter::once((Path::new("inf.lock"), self.lock.as_str())))
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn source_map(&self) -> String {
        self.maps
            .iter()
            .map(|m| format!("{}..{} {}\n", m.first, m.last, m.path.display()))
            .collect()
    }
}

/// Create or explicitly refresh a deterministic lockfile for a checked project.
/// The root source is not locked, so ordinary application edits remain possible.
pub fn lock(path: &Path) -> PResult<String> {
    let project = Project::unlocked(path)?;
    let dest = project.root.join("inf.lock");
    let existing = match fs::symlink_metadata(&dest) {
        Ok(m) => {
            if !m.file_type().is_file() {
                return Err("refuse non-regular inf.lock".into());
            }
            let old = read_bounded(&dest, MAX_MANIFEST)?;
            if !old.starts_with(LOCK_HEADER) {
                return Err("refuse to overwrite unrecognized inf.lock".into());
            }
            if old == project.lock {
                return Ok(project.lock);
            }
            true
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        Err(e) => return Err(e.to_string()),
    };
    let id = TEMP.fetch_add(1, Ordering::Relaxed);
    let temporary = project
        .root
        .join(format!(".inf-lock-{}-{id}", std::process::id()));
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|e| e.to_string())?;
    let result = (|| -> PResult<()> {
        f.write_all(project.lock.as_bytes())
            .map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
        drop(f);
        if existing {
            fs::rename(&temporary, &dest).map_err(|e| format!("replace lockfile: {e}"))?;
        } else {
            fs::hard_link(&temporary, &dest).map_err(|e| format!("create lockfile: {e}"))?;
        }
        Ok(())
    })();
    let _ = fs::remove_file(temporary);
    result?;
    Ok(project.lock)
}
/// Scaffold an entirely new directory, never overwriting existing files.
pub fn new_project(path: &Path) -> PResult<()> {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("invalid project path")?;
    if !ident(name) || reserved_alias(name) {
        return Err("project folder name must be an unreserved identifier".into());
    }
    fs::create_dir(path).map_err(|e| format!("create project: {e}"))?;
    // The directory did not exist before this operation. Refuse any
    // concurrently created paths through create_new and leave partial files on error.
    fs::create_dir(path.join("src")).map_err(|e| e.to_string())?;
    let manifest=format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nkind = \"bin\"\nentry = \"src/main.infy\"\n\n[dependencies]\n");
    for (name, content) in [
        ("inf.toml", manifest.as_str()),
        (
            "src/main.infy",
            "fn main() { print(\"Hello, INFINITE!\"); }\n",
        ),
    ] {
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path.join(name))
            .and_then(|mut f| f.write_all(content.as_bytes()))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Install one source-only leaf library. No build scripts or executable payloads.
/// The caller supplies previously verified bytes. Existing dependency aliases
/// and directories are never replaced. The root manifest and lock are updated
/// only for a checked graph; an invalid library is rolled back.
pub fn install_library(path: &Path, alias: &str, manifest_text: &str, source: &str) -> PResult<()> {
    write_library(path, alias, manifest_text, source, false)
}

pub fn update_library(path: &Path, alias: &str, manifest_text: &str, source: &str) -> PResult<()> {
    write_library(path, alias, manifest_text, source, true)
}

fn write_library(
    path: &Path,
    alias: &str,
    manifest_text: &str,
    source: &str,
    update: bool,
) -> PResult<()> {
    if !ident(alias) || reserved_alias(alias) {
        return Err("invalid or reserved dependency alias".into());
    }
    let library = parse_manifest(manifest_text)?;
    if !library.library || !library.dependencies.is_empty() {
        return Err("install requires a leaf library (kind = lib, no dependencies)".into());
    }
    if source.len() > MAX_SOURCE {
        return Err("package source size limit exceeded".into());
    }
    parser::parse(source).map_err(|e| e.to_string())?;
    let root = path.canonicalize().map_err(|e| e.to_string())?;
    let manifest_path = root.join("inf.toml");
    if !fs::symlink_metadata(&manifest_path)
        .map_err(|e| e.to_string())?
        .file_type()
        .is_file()
    {
        return Err("project manifest must be a regular file".into());
    }
    let original = read_bounded(&manifest_path, MAX_MANIFEST)?;
    let mut root_manifest = parse_manifest(&original)?;
    if update {
        let checked = Project::load(&root)?;
        let location = checked
            .manifest
            .dependencies
            .get(alias)
            .ok_or("unknown dependency alias")?;
        let old = dependency_manifest(&root, location)?;
        if old.name != library.name {
            return Err("package update cannot change package identity".into());
        }
    } else if root_manifest.dependencies.contains_key(alias) {
        return Err("dependency alias already exists".into());
    }
    let vendor = root.join("vendor");
    match fs::create_dir(&vendor) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.to_string()),
    }
    if !fs::symlink_metadata(&vendor)
        .map_err(|e| e.to_string())?
        .file_type()
        .is_dir()
    {
        return Err("vendor must be a real directory".into());
    }
    // Updates never overwrite previous package contents. A removed package
    // can be reinstalled without deleting or taking ownership of old files.
    let content_id = sha256(
        format!(
            "{}:{}",
            sha256(manifest_text.as_bytes()),
            sha256(source.as_bytes())
        )
        .as_bytes(),
    );
    let mut candidates = std::iter::once(alias.to_owned())
        .filter(|_| !update)
        .chain((0..32).map(|n| format!("{alias}-{}-{n}", &content_id[..16])));
    let (directory, dest) = loop {
        let directory = candidates.next().ok_or("no free dependency directory")?;
        let dest = vendor.join(&directory);
        match fs::create_dir(&dest) {
            Ok(()) => break (directory, dest),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("create dependency directory: {e}")),
        }
    };
    let mut changed = false;
    let result = (|| -> PResult<()> {
        let entry = dest.join(&library.entry);
        fs::create_dir_all(entry.parent().ok_or("invalid library entry")?)
            .map_err(|e| e.to_string())?;
        for (file, text) in [(dest.join("inf.toml"), manifest_text), (entry, source)] {
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(file)
                .and_then(|mut f| f.write_all(text.as_bytes()))
                .map_err(|e| e.to_string())?;
        }
        root_manifest
            .dependencies
            .insert(alias.into(), format!("vendor/{directory}"));
        let updated = format_manifest(&root_manifest);
        if read_bounded(&manifest_path, MAX_MANIFEST)? != original {
            return Err("project manifest changed during installation".into());
        }
        replace_manifest(&manifest_path, &updated)?;
        changed = true;
        lock(&root)?;
        Ok(())
    })();
    if result.is_err() {
        if changed {
            replace_manifest(&manifest_path, &original)?;
        }
        fs::remove_dir_all(&dest).map_err(|e| format!("remove failed installation: {e}"))?;
    }
    result
}

fn format_manifest(manifest: &Manifest) -> String {
    let mut text = format!(
        "[package]\nname = \"{}\"\nversion = \"{}\"\nkind = \"{}\"\nentry = \"{}\"\n\n[dependencies]\n",
        manifest.name,
        manifest.version,
        if manifest.library { "lib" } else { "bin" },
        manifest.entry
    );
    use std::fmt::Write as _;
    for (name, location) in &manifest.dependencies {
        writeln!(text, "{name} = \"{location}\"").unwrap();
    }
    text
}

fn dependency_manifest(root: &Path, location: &str) -> PResult<Manifest> {
    let child = inside(root, &root.join(location))?;
    parse_manifest(&read_bounded(
        &inside(&child, &child.join("inf.toml"))?,
        MAX_MANIFEST,
    )?)
}

/// Show direct dependencies in a checked, locked project.
pub fn installed_libraries(path: &Path) -> PResult<String> {
    let project = Project::load(path)?;
    let mut output = String::new();
    use std::fmt::Write as _;
    for (alias, location) in &project.manifest.dependencies {
        let library = dependency_manifest(&project.root, location)?;
        writeln!(
            output,
            "{alias}\t{}\t{}\t{location}",
            library.name, library.version
        )
        .unwrap();
    }
    Ok(output)
}

/// Detach a direct dependency without deleting any source files.
pub fn remove_library(path: &Path, alias: &str) -> PResult<()> {
    let project = Project::load(path)?;
    let dest = project.root.join("inf.toml");
    if !fs::symlink_metadata(&dest)
        .map_err(|e| e.to_string())?
        .file_type()
        .is_file()
    {
        return Err("project manifest must be a regular file".into());
    }
    let original = read_bounded(&dest, MAX_MANIFEST)?;
    let mut manifest = parse_manifest(&original)?;
    manifest
        .dependencies
        .remove(alias)
        .ok_or("unknown dependency alias")?;
    replace_manifest(&dest, &format_manifest(&manifest))?;
    if let Err(error) = lock(&project.root) {
        replace_manifest(&dest, &original)?;
        return Err(error);
    }
    Ok(())
}

fn replace_manifest(path: &Path, text: &str) -> PResult<()> {
    let id = TEMP.fetch_add(1, Ordering::Relaxed);
    let temp = path.with_file_name(format!(".inf-manifest-{}-{id}", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(|e| e.to_string())?;
    let result = (|| -> PResult<()> {
        file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        fs::rename(&temp, path).map_err(|e| e.to_string())
    })();
    let _ = fs::remove_file(temp);
    result
}

pub fn add_local_library(path: &Path, alias: &str, library: &Path) -> PResult<()> {
    let root = library.canonicalize().map_err(|e| e.to_string())?;
    let manifest = read_bounded(&inside(&root, &root.join("inf.toml"))?, MAX_MANIFEST)?;
    let entry = parse_manifest(&manifest)?.entry;
    let source = read_bounded(&inside(&root, &root.join(entry))?, MAX_SOURCE)?;
    install_library(path, alias, &manifest, &source)
}

pub fn update_local_library(path: &Path, alias: &str, library: &Path) -> PResult<()> {
    let root = library.canonicalize().map_err(|e| e.to_string())?;
    let manifest = read_bounded(&inside(&root, &root.join("inf.toml"))?, MAX_MANIFEST)?;
    let entry = parse_manifest(&manifest)?.entry;
    let source = read_bounded(&inside(&root, &root.join(entry))?, MAX_SOURCE)?;
    update_library(path, alias, &manifest, &source)
}
