//! Release downloads are explicit, bounded and hash-verified. No downloaded
//! installer is executed automatically and SHA-256 is not publisher signing.
use crate::{console::Progress, digest::sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub const REPO: &str = "https://github.com/KBRDevUz/infinite/releases/download";
const API: &str = "https://api.github.com/repos/KBRDevUz/infinite/releases?per_page=50";
const MAX_INSTALLER: usize = 128 * 1024 * 1024;
const MAX_API: usize = 4 * 1024 * 1024;

pub fn fetch(url: &str, limit: usize, label: &str) -> Result<Vec<u8>, String> {
    if !url.starts_with("https://")
        || url.len() > 2048
        || url
            .bytes()
            .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
    {
        return Err("invalid HTTPS URL".into());
    }
    let progress = Progress::start(label);
    let result = (|| {
        let mut command = Command::new("curl");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let mut child = command
            .args([
                "--disable",
                "--globoff",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--location",
                "--max-redirs",
                "4",
                "--fail",
                "--silent",
                "--show-error",
                "--connect-timeout",
                "12",
                "--max-time",
                "120",
                "--max-filesize",
                &limit.to_string(),
                "--user-agent",
                "INFINITE-toolchain",
                "--url",
                url,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("HTTPS download requires curl: {e}"))?;
        let mut bytes = Vec::new();
        let read = child
            .stdout
            .take()
            .expect("piped stdout")
            .take(limit as u64 + 1)
            .read_to_end(&mut bytes);
        if read.is_err() || bytes.len() > limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err("download failed or exceeded size limit".into());
        }
        if !child.wait().map_err(|e| e.to_string())?.success() {
            return Err("HTTPS download failed".into());
        }
        Ok(bytes)
    })();
    progress.finish(result.is_ok());
    result
}

pub fn read_bounded(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !meta.file_type().is_file() || meta.len() > limit as u64 {
        return Err("unsafe or oversized local download file".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Err("linked download file".into());
        }
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > limit {
        return Err("download file exceeds limit".into());
    }
    Ok(bytes)
}
pub fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    let result = f.write_all(bytes).and_then(|()| f.sync_all());
    drop(f);
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result.map_err(|e| e.to_string())
}
pub fn check_digest(data: &[u8], expected: &str) -> Result<(), String> {
    if expected.len() != 64
        || !expected.bytes().all(|b| b.is_ascii_hexdigit())
        || !sha256(data).eq_ignore_ascii_case(expected)
    {
        return Err("SHA-256 mismatch; nothing installed".into());
    }
    Ok(())
}

// Small strict JSON reader for bounded release metadata. Reject duplicate keys,
// malformed escapes/numbers, excessive nesting and trailing input.
#[derive(Debug)]
enum Json {
    Null,
    Bool(bool),
    Text(String),
    Number,
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}
impl Json {
    fn object(&self) -> Result<&BTreeMap<String, Json>, String> {
        if let Self::Object(v) = self {
            Ok(v)
        } else {
            Err("expected JSON object".into())
        }
    }
    fn text(&self) -> Option<&str> {
        if let Self::Text(v) = self {
            Some(v)
        } else {
            None
        }
    }
    fn boolean(&self) -> Option<bool> {
        if let Self::Bool(v) = self {
            Some(*v)
        } else {
            None
        }
    }
    fn array(&self) -> Result<&[Json], String> {
        if let Self::Array(v) = self {
            Ok(v)
        } else {
            Err("expected JSON array".into())
        }
    }
}
struct Parser<'a> {
    s: &'a str,
    pos: usize,
}
impl<'a> Parser<'a> {
    fn ws(&mut self) {
        while self
            .s
            .as_bytes()
            .get(self.pos)
            .is_some_and(|b| matches!(*b, b' ' | b'\t' | b'\r' | b'\n'))
        {
            self.pos += 1;
        }
    }
    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        if self.s.as_bytes().get(self.pos) == Some(&c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn word(&mut self, w: &str) -> bool {
        if self.s[self.pos..].starts_with(w) {
            self.pos += w.len();
            true
        } else {
            false
        }
    }
    fn hex(&mut self) -> Result<u16, String> {
        let v = self
            .s
            .get(self.pos..self.pos + 4)
            .ok_or("truncated JSON escape")?;
        if !v.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("invalid JSON escape".into());
        }
        self.pos += 4;
        u16::from_str_radix(v, 16).map_err(|e| e.to_string())
    }
    fn string(&mut self) -> Result<String, String> {
        if !self.eat(b'"') {
            return Err("expected JSON string".into());
        }
        let mut out = String::new();
        loop {
            let c = self.s[self.pos..]
                .chars()
                .next()
                .ok_or("unterminated JSON string")?;
            self.pos += c.len_utf8();
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let e = self
                        .s
                        .as_bytes()
                        .get(self.pos)
                        .copied()
                        .ok_or("truncated JSON escape")?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.hex()?;
                            let n = if (0xd800..=0xdbff).contains(&hi) {
                                if !self.word("\\u") {
                                    return Err("missing surrogate pair".into());
                                }
                                let lo = self.hex()?;
                                if !(0xdc00..=0xdfff).contains(&lo) {
                                    return Err("invalid surrogate pair".into());
                                }
                                0x10000
                                    + ((u32::from(hi) - 0xd800) << 10)
                                    + (u32::from(lo) - 0xdc00)
                            } else {
                                u32::from(hi)
                            };
                            out.push(char::from_u32(n).ok_or("invalid JSON unicode scalar")?);
                        }
                        _ => return Err("invalid JSON escape".into()),
                    }
                }
                c if (c as u32) < 32 => return Err("JSON control character".into()),
                c => out.push(c),
            }
        }
    }
    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > 32 {
            return Err("JSON depth limit".into());
        }
        self.ws();
        match self.s.as_bytes().get(self.pos).copied() {
            Some(b'"') => Ok(Json::Text(self.string()?)),
            Some(b'{') => {
                self.pos += 1;
                let mut map = BTreeMap::new();
                if self.eat(b'}') {
                    return Ok(Json::Object(map));
                }
                loop {
                    let key = self.string()?;
                    if !self.eat(b':') {
                        return Err("expected JSON colon".into());
                    }
                    let val = self.value(depth + 1)?;
                    if map.insert(key, val).is_some() {
                        return Err("duplicate JSON field".into());
                    }
                    if self.eat(b'}') {
                        break;
                    }
                    if !self.eat(b',') {
                        return Err("expected JSON comma".into());
                    }
                }
                Ok(Json::Object(map))
            }
            Some(b'[') => {
                self.pos += 1;
                let mut array = Vec::new();
                if self.eat(b']') {
                    return Ok(Json::Array(array));
                }
                loop {
                    array.push(self.value(depth + 1)?);
                    if self.eat(b']') {
                        break;
                    }
                    if !self.eat(b',') {
                        return Err("expected JSON comma".into());
                    }
                }
                Ok(Json::Array(array))
            }
            Some(b't') if self.word("true") => Ok(Json::Bool(true)),
            Some(b'f') if self.word("false") => Ok(Json::Bool(false)),
            Some(b'n') if self.word("null") => Ok(Json::Null),
            Some(b'-' | b'0'..=b'9') => {
                let start = self.pos;
                while self
                    .s
                    .as_bytes()
                    .get(self.pos)
                    .is_some_and(|b| matches!(*b, b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-'))
                {
                    self.pos += 1;
                }
                if self.s[start..self.pos].parse::<f64>().is_err() {
                    return Err("invalid JSON number".into());
                }
                Ok(Json::Number)
            }
            _ => Err("invalid JSON value".into()),
        }
    }
}
fn json(bytes: &[u8]) -> Result<Json, String> {
    if bytes.len() > MAX_API {
        return Err("release metadata too large".into());
    }
    let mut p = Parser {
        s: std::str::from_utf8(bytes).map_err(|e| e.to_string())?,
        pos: 0,
    };
    let value = p.value(0)?;
    p.ws();
    if p.pos != p.s.len() {
        return Err("trailing JSON data".into());
    }
    Ok(value)
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
    stage: u8,
    serial: [u32; 4],
}
fn version(s: &str) -> Option<Version> {
    let s = s.strip_prefix('v').unwrap_or(s);
    let (core, pre) = s.split_once('-').map_or((s, None), |(a, b)| (a, Some(b)));
    let mut c = core.split('.');
    let major = c.next()?.parse().ok()?;
    let minor = c.next()?.parse().ok()?;
    let patch = c.next()?.parse().ok()?;
    if c.next().is_some() {
        return None;
    }
    let mut serial = [0; 4];
    let stage = if let Some(pre) = pre {
        let mut p = pre.split('.');
        let stage = match p.next()? {
            "alpha" => 0,
            "beta" => 1,
            "rc" => 2,
            _ => return None,
        };
        serial[0] = p.next()?.parse().ok()?;
        for (i, n) in p.enumerate() {
            *serial.get_mut(i + 1)? = n.parse().ok()?;
        }
        stage
    } else {
        3
    };
    Some(Version {
        major,
        minor,
        patch,
        stage,
        serial,
    })
}
#[derive(Debug)]
struct Release {
    tag: String,
    asset: String,
    url: String,
    checksum: String,
    digest: Option<String>,
}
fn host_asset() -> Result<&'static str, String> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Ok("infinite-windows-x64-setup.exe"),
        ("linux", "x86_64") => Ok("infinite-linux-x64.run"),
        ("macos", "aarch64") => Ok("infinite-macos-arm64.command"),
        _ => Err("no published installer for this host".into()),
    }
}
fn select(bytes: &[u8], asset: &str, chosen: Option<&str>) -> Result<Release, String> {
    let root = json(bytes)?;
    let mut best: Option<(Version, Release)> = None;
    for r in root.array()? {
        let fields = r.object()?;
        if fields.get("draft").and_then(Json::boolean) != Some(false) {
            continue;
        }
        let Some(tag) = fields
            .get("tag_name")
            .and_then(Json::text)
            .filter(|x| x.starts_with('v'))
        else {
            continue;
        };
        if chosen.is_some_and(|wanted| wanted != tag) {
            continue;
        }
        let Some(v) = version(tag) else {
            continue;
        };
        if best.as_ref().is_some_and(|(prior, _)| v <= *prior) {
            continue;
        }
        let assets = fields
            .get("assets")
            .ok_or("missing release assets")?
            .array()?;
        let mut url = None;
        let mut checksum = None;
        let mut digest = None;
        for entry in assets {
            let a = entry.object()?;
            if a.get("state").and_then(Json::text) != Some("uploaded") {
                continue;
            }
            let Some(name) = a.get("name").and_then(Json::text) else {
                continue;
            };
            let Some(link) = a.get("browser_download_url").and_then(Json::text) else {
                continue;
            };
            if link != format!("{REPO}/{tag}/{name}") {
                continue;
            }
            if name == asset {
                url = Some(link.to_owned());
                digest = a
                    .get("digest")
                    .and_then(Json::text)
                    .and_then(|x| x.strip_prefix("sha256:"))
                    .map(str::to_owned);
            } else if name == format!("{asset}.sha256") {
                checksum = Some(link.to_owned());
            }
        }
        if let (Some(url), Some(checksum)) = (url, checksum) {
            best = Some((
                v,
                Release {
                    tag: tag.to_owned(),
                    asset: asset.to_owned(),
                    url,
                    checksum,
                    digest,
                },
            ));
        }
    }
    best.map(|(_, r)| r)
        .ok_or_else(|| "no matching verified-asset toolchain release found".into())
}
fn checksum_line(bytes: &[u8], asset: &str) -> Result<String, String> {
    let s = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let pieces: Vec<_> = s.split_whitespace().collect();
    if pieces.len() != 2
        || pieces[1] != asset
        || pieces[0].len() != 64
        || !pieces[0].bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err("invalid release checksum".into());
    }
    Ok(pieces[0].to_owned())
}
fn download(release: &Release, directory: &Path) -> Result<String, String> {
    if !directory.is_dir() {
        return Err("download directory must already exist".into());
    }
    let destination = directory.join(&release.asset);
    let checksum_path = directory.join(format!("{}.sha256", release.asset));
    if fs::symlink_metadata(&destination).is_ok() || fs::symlink_metadata(&checksum_path).is_ok() {
        return Err("download destination already exists".into());
    }
    let checksum = fetch(&release.checksum, 1024, "Downloading SHA-256")?;
    let digest = checksum_line(&checksum, &release.asset)?;
    if release
        .digest
        .as_ref()
        .is_some_and(|v| !v.eq_ignore_ascii_case(&digest))
    {
        return Err("release API digest differs from checksum".into());
    }
    let data = fetch(
        &release.url,
        MAX_INSTALLER,
        "Downloading INFINITE installer",
    )?;
    check_digest(&data, &digest)?;
    write_new(&destination, &data)?;
    if let Err(e) = write_new(&checksum_path, &checksum) {
        let _ = fs::remove_file(&destination);
        return Err(e);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&destination, fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }
    Ok(format!("Downloaded {}\nSHA-256: {digest}\nInstaller not executed. Review publisher trust and launch it explicitly.\n",destination.display()))
}
pub fn command(args: &[String]) -> Result<String, String> {
    let (destination,chosen)=match args{
        [mode] if mode=="check"=>(None,None),
        [mode,dir] if mode=="download"=>(Some(PathBuf::from(dir)),None),
        [mode,dir,flag,tag] if mode=="download"&&flag=="--version"=>(Some(PathBuf::from(dir)),Some(tag.as_str())),
        _=>return Err("usage: inf update check | inf update download EXISTING-DIRECTORY [--version vX.Y.Z-alpha.N]".into()),
    };
    let data = fetch(API, MAX_API, "Checking INFINITE releases")?;
    let release = select(&data, host_asset()?, chosen)?;
    if let Some(directory) = destination {
        return download(&release, &directory);
    }
    let current =
        version(env!("CARGO_PKG_VERSION")).ok_or("invalid installed toolchain version")?;
    let latest = version(&release.tag).ok_or("invalid release version")?;
    Ok(format!(
        "Installed: {}\nAvailable: {}\n{}\n{}\n",
        env!("CARGO_PKG_VERSION"),
        release.tag,
        if latest > current {
            "Update available"
        } else {
            "No newer toolchain found"
        },
        release.url
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions_compare_numerically_and_skip_editors() {
        assert!(version("v0.1.0-alpha.2.1.1") > version("v0.1.0-alpha.2.1"));
        assert!(version("v0.1.0-alpha.10") > version("v0.1.0-alpha.2"));
        assert!(version("vsc.0.2.2").is_none());
        assert!(version("v0.1.0") > version("v0.1.0-rc.9"));
    }
    #[test]
    fn selects_uploaded_exact_assets() {
        let asset = "infinite-linux-x64.run";
        let base = format!("{REPO}/v0.1.0-alpha.2.1.1");
        let data = format!(
            r#"[{{"draft":false,"tag_name":"vsc.0.2.2","assets":[]}},{{"draft":true,"tag_name":"v9.0.0","assets":[]}},{{"draft":false,"tag_name":"v0.1.0-alpha.2.1.1","assets":[{{"name":"{asset}","state":"uploaded","browser_download_url":"{base}/{asset}"}},{{"name":"{asset}.sha256","state":"uploaded","browser_download_url":"{base}/{asset}.sha256"}}]}}]"#
        );
        assert_eq!(
            select(data.as_bytes(), asset, None).unwrap().tag,
            "v0.1.0-alpha.2.1.1"
        );
        assert!(select(data.as_bytes(), asset, Some("v0.9.0")).is_err());
        assert!(json(br#"{"draft":true,"draft":false}"#).is_err());
        assert!(check_digest(b"x", &"0".repeat(64)).is_err());
        assert!(checksum_line(b"bad ../file", asset).is_err());
    }
}
