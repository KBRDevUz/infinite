//! Explicit, hash-pinned HTTPS installation of source-only leaf packages.
use crate::{digest::sha256, project, state::Cache};
use std::{
    collections::BTreeMap,
    env,
    fs::File,
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

fn valid_hash(expected: &str) -> bool {
    expected.len() == 64 && expected.bytes().all(|b| b.is_ascii_hexdigit())
}

fn https_url(url: &str) -> bool {
    url.starts_with("https://")
        && url.len() <= 2048
        && url[8..]
            .split('/')
            .next()
            .is_some_and(|host| !host.is_empty() && !host.contains('@'))
        && !url
            .bytes()
            .any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
        && !url.contains(['?', '#', '\\'])
}

pub fn verify_hash(bytes: &[u8], expected: &str) -> Result<(), String> {
    if !valid_hash(expected) {
        return Err("expected a 64-character SHA-256 digest".into());
    }
    if !sha256(bytes).eq_ignore_ascii_case(expected) {
        return Err("package SHA-256 mismatch; nothing installed".into());
    }
    Ok(())
}

fn download(url: &str, max: usize, expected: &str) -> Result<String, String> {
    if !https_url(url) {
        return Err("package download requires an HTTPS URL".into());
    }
    if !valid_hash(expected) {
        return Err("expected a 64-character SHA-256 digest".into());
    }
    let mode = match env::var("INFINITE_CACHE_MODE") {
        Ok(mode) => mode,
        Err(env::VarError::NotPresent) => "online".into(),
        Err(env::VarError::NotUnicode(_)) => {
            return Err("INFINITE_CACHE_MODE must be valid Unicode".into());
        }
    };
    if !matches!(mode.as_str(), "online" | "offline" | "refresh" | "off") {
        return Err("INFINITE_CACHE_MODE must be online, offline, refresh or off".into());
    }
    let cache = if mode == "off" {
        None
    } else {
        match Cache::discover() {
            Ok(cache) => Some(cache),
            Err(error) if mode == "offline" => {
                return Err(format!("Offline cache unavailable: {error}"))
            }
            Err(_) => None,
        }
    };
    if matches!(mode.as_str(), "online" | "offline") {
        if let Some(cache) = &cache {
            match cache.get(expected, max) {
                Ok(Some(bytes)) => {
                    return String::from_utf8(bytes)
                        .map_err(|_| "Cached package is not UTF-8".into());
                }
                Err(error) if mode == "offline" => {
                    return Err(format!("Offline cache rejected object: {error}"))
                }
                _ => {}
            }
        }
        if mode == "offline" {
            return Err("Offline cache miss; no network request made".into());
        }
    }
    // No shell, curl config, redirects, protocol fallback, archive extraction,
    // or installer execution. The stream itself is bounded even if the server
    // omits its length or curl does not enforce max-filesize.
    let mut child = Command::new("curl")
        .args([
            "--disable",
            "--proto",
            "=https",
            "--globoff",
            "--fail",
            "--silent",
            "--show-error",
            "--max-time",
            "30",
            "--max-filesize",
            &max.to_string(),
            "--url",
            url,
        ])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("HTTPS package installation requires curl: {e}"))?;
    let mut bytes = Vec::new();
    let result = child
        .stdout
        .take()
        .expect("piped stdout")
        .take(max as u64 + 1)
        .read_to_end(&mut bytes);
    if result.is_err() || bytes.len() > max {
        let _ = child.kill();
        let _ = child.wait();
        return Err("package download failed or exceeded size limit".into());
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("package download failed".into());
    }
    verify_hash(&bytes, expected)?;
    let text = String::from_utf8(bytes).map_err(|_| "package is not UTF-8".to_owned())?;
    if let Some(cache) = &cache {
        // An unavailable or read-only cache must not break verified online use.
        let _ = cache.put(expected, text.as_bytes());
    }
    Ok(text)
}

fn download_leaf(
    base_url: &str,
    manifest_hash: &str,
    source_hash: &str,
    identity: Option<(&str, &str)>,
) -> Result<(String, String), String> {
    if !https_url(base_url) || !valid_hash(manifest_hash) || !valid_hash(source_hash) {
        return Err("package requires a clean HTTPS base URL and two SHA-256 digests".into());
    }
    let base = base_url.trim_end_matches('/');
    let manifest = download(&format!("{base}/inf.toml"), 64 * 1024, manifest_hash)?;
    let parsed = project::parse_manifest(&manifest)?;
    if !parsed.library || !parsed.dependencies.is_empty() {
        return Err("remote package must be a source-only leaf library".into());
    }
    if identity.is_some_and(|(name, version)| parsed.name != name || parsed.version != version) {
        return Err("registry package identity does not match manifest".into());
    }
    let source = download(&format!("{base}/{}", parsed.entry), 1_048_576, source_hash)?;
    Ok((manifest, source))
}

pub fn install(
    root: &Path,
    alias: &str,
    base_url: &str,
    manifest_hash: &str,
    source_hash: &str,
) -> Result<(), String> {
    let (manifest, source) = download_leaf(base_url, manifest_hash, source_hash, None)?;
    project::install_library(root, alias, &manifest, &source)
}

pub fn update(
    root: &Path,
    alias: &str,
    base_url: &str,
    manifest_hash: &str,
    source_hash: &str,
) -> Result<(), String> {
    let (manifest, source) = download_leaf(base_url, manifest_hash, source_hash, None)?;
    project::update_library(root, alias, &manifest, &source)
}

const MAX_INDEX: usize = 256 * 1024;
const INDEX_HEADER: &str = "INFINITE-REGISTRY 1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryEntry {
    pub name: String,
    pub version: String,
    pub url: String,
    pub manifest_hash: String,
    pub source_hash: String,
}

pub struct Registry {
    entries: BTreeMap<(String, String), RegistryEntry>,
}

impl Registry {
    /// Parse a small, immutable exact-version registry. No implicit trust or
    /// automatic selection of a newer version from an untrusted catalog.
    pub fn parse(text: &str, digest: &str) -> Result<Self, String> {
        if text.len() > MAX_INDEX {
            return Err("registry size limit exceeded".into());
        }
        verify_hash(text.as_bytes(), digest)?;
        let mut lines = text.lines();
        if lines.next() != Some(INDEX_HEADER) {
            return Err("unsupported registry header".into());
        }
        let mut entries = BTreeMap::new();
        for line in lines {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fields: Vec<_> = line.split('\t').collect();
            let [name, version, url, manifest_hash, source_hash] = fields.as_slice() else {
                return Err("registry rows require five tab-separated fields".into());
            };
            if entries.len() >= 512
                || !project::ident(name)
                || project::reserved_alias(name)
                || !project::semver(version)
                || !https_url(url)
                || !valid_hash(manifest_hash)
                || !valid_hash(source_hash)
            {
                return Err("invalid registry entry or entry limit exceeded".into());
            }
            let entry = RegistryEntry {
                name: (*name).into(),
                version: (*version).into(),
                url: (*url).into(),
                manifest_hash: (*manifest_hash).into(),
                source_hash: (*source_hash).into(),
            };
            if entries
                .insert((entry.name.clone(), entry.version.clone()), entry)
                .is_some()
            {
                return Err("duplicate registry package version".into());
            }
        }
        Ok(Self { entries })
    }

    /// The caller must explicitly supply the registry SHA-256, even for a
    /// local snapshot. The remote path uses the same bounded HTTPS transport.
    pub fn load(location: &str, digest: &str) -> Result<Self, String> {
        let text = if location.starts_with("https://") {
            download(location, MAX_INDEX, digest)?
        } else {
            let path = Path::new(location);
            if !path.is_file() {
                return Err("registry must be an HTTPS URL or local regular file".into());
            }
            let mut bytes = Vec::new();
            File::open(path)
                .and_then(|file| file.take(MAX_INDEX as u64 + 1).read_to_end(&mut bytes))
                .map_err(|e| e.to_string())?;
            String::from_utf8(bytes).map_err(|_| "registry is not UTF-8")?
        };
        Self::parse(&text, digest)
    }

    pub fn get(&self, name: &str, version: &str) -> Option<&RegistryEntry> {
        self.entries.get(&(name.into(), version.into()))
    }

    /// Stable, machine-readable package/version listing.
    pub fn list(&self) -> String {
        self.entries
            .values()
            .map(|entry| format!("{}\t{}\n", entry.name, entry.version))
            .collect()
    }

    pub fn install(
        &self,
        root: &Path,
        alias: &str,
        name: &str,
        version: &str,
        update: bool,
    ) -> Result<(), String> {
        let entry = self
            .get(name, version)
            .ok_or("package/version not found in registry")?;
        let (manifest, source) = download_leaf(
            &entry.url,
            &entry.manifest_hash,
            &entry.source_hash,
            Some((name, version)),
        )?;
        if update {
            project::update_library(root, alias, &manifest, &source)
        } else {
            project::install_library(root, alias, &manifest, &source)
        }
    }
}

pub const BUNDLED: &[&str] = &[
    "anglesx",
    "colorx",
    "combinx",
    "decimalx",
    "geomx",
    "integerx",
    "interpx",
    "mathx",
    "metricx",
    "motionx",
    "physicsx",
    "probx",
    "rangesx",
    "scalex",
    "seriesx",
    "statsx",
    "textx",
    "unitsx",
    "vec2x",
    "vectorx",
    "buildx",
    "validatex",
    "algox",
    "timex",
    "budgetx",
    "geometryx",
    "layoutx",
    "logx",
];

pub fn builtin(root: &Path, name: &str) -> Result<(), String> {
    let (manifest, source) = match name {
        "mathx" => (
            include_str!("../packages/mathx/inf.toml"),
            include_str!("../packages/mathx/src/lib.infy"),
        ),
        "textx" => (
            include_str!("../packages/textx/inf.toml"),
            include_str!("../packages/textx/src/lib.infy"),
        ),
        "statsx" => (
            include_str!("../packages/statsx/inf.toml"),
            include_str!("../packages/statsx/src/lib.infy"),
        ),
        "geomx" => (
            include_str!("../packages/geomx/inf.toml"),
            include_str!("../packages/geomx/src/lib.infy"),
        ),
        "unitsx" => (
            include_str!("../packages/unitsx/inf.toml"),
            include_str!("../packages/unitsx/src/lib.infy"),
        ),
        "decimalx" => (
            include_str!("../packages/decimalx/inf.toml"),
            include_str!("../packages/decimalx/src/lib.infy"),
        ),
        "vectorx" => (
            include_str!("../packages/vectorx/inf.toml"),
            include_str!("../packages/vectorx/src/lib.infy"),
        ),
        "interpx" => (
            include_str!("../packages/interpx/inf.toml"),
            include_str!("../packages/interpx/src/lib.infy"),
        ),
        "probx" => (
            include_str!("../packages/probx/inf.toml"),
            include_str!("../packages/probx/src/lib.infy"),
        ),
        "physicsx" => (
            include_str!("../packages/physicsx/inf.toml"),
            include_str!("../packages/physicsx/src/lib.infy"),
        ),
        "integerx" => (
            include_str!("../packages/integerx/inf.toml"),
            include_str!("../packages/integerx/src/lib.infy"),
        ),
        "colorx" => (
            include_str!("../packages/colorx/inf.toml"),
            include_str!("../packages/colorx/src/lib.infy"),
        ),
        "anglesx" => (
            include_str!("../packages/anglesx/inf.toml"),
            include_str!("../packages/anglesx/src/lib.infy"),
        ),
        "combinx" => (
            include_str!("../packages/combinx/inf.toml"),
            include_str!("../packages/combinx/src/lib.infy"),
        ),
        "motionx" => (
            include_str!("../packages/motionx/inf.toml"),
            include_str!("../packages/motionx/src/lib.infy"),
        ),
        "rangesx" => (
            include_str!("../packages/rangesx/inf.toml"),
            include_str!("../packages/rangesx/src/lib.infy"),
        ),
        "seriesx" => (
            include_str!("../packages/seriesx/inf.toml"),
            include_str!("../packages/seriesx/src/lib.infy"),
        ),
        "scalex" => (
            include_str!("../packages/scalex/inf.toml"),
            include_str!("../packages/scalex/src/lib.infy"),
        ),
        "metricx" => (
            include_str!("../packages/metricx/inf.toml"),
            include_str!("../packages/metricx/src/lib.infy"),
        ),
        "vec2x" => (
            include_str!("../packages/vec2x/inf.toml"),
            include_str!("../packages/vec2x/src/lib.infy"),
        ),
        "buildx" => (
            include_str!("../packages/buildx/inf.toml"),
            include_str!("../packages/buildx/src/lib.infy"),
        ),
        "validatex" => (
            include_str!("../packages/validatex/inf.toml"),
            include_str!("../packages/validatex/src/lib.infy"),
        ),
        "algox" => (
            include_str!("../packages/algox/inf.toml"),
            include_str!("../packages/algox/src/lib.infy"),
        ),
        "timex" => (
            include_str!("../packages/timex/inf.toml"),
            include_str!("../packages/timex/src/lib.infy"),
        ),
        "budgetx" => (
            include_str!("../packages/budgetx/inf.toml"),
            include_str!("../packages/budgetx/src/lib.infy"),
        ),
        "geometryx" => (
            include_str!("../packages/geometryx/inf.toml"),
            include_str!("../packages/geometryx/src/lib.infy"),
        ),
        "layoutx" => (
            include_str!("../packages/layoutx/inf.toml"),
            include_str!("../packages/layoutx/src/lib.infy"),
        ),
        "logx" => (
            include_str!("../packages/logx/inf.toml"),
            include_str!("../packages/logx/src/lib.infy"),
        ),
        _ => return Err("unknown bundled package; use inf pkg list".into()),
    };
    project::install_library(root, name, manifest, source)
}
