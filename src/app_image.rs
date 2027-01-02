//! Standalone host desktop image. The compiler emits bounded optimized IR,
//! not Rust source. The installed precompiled INFINITE CLI supplies the VM
//! and native OS widgets. The payload is independently verified on launch.
use crate::{
    backend::Backend,
    digest::sha256,
    ir::Module,
    native_image::codec,
    ui_config,
    ui_session::{self, Session},
};
use std::{
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::Path,
};

#[cfg(not(target_os = "macos"))]
use std::{fs::OpenOptions, io::Write};

#[path = "app_pack.rs"]
mod pack;

type Result<T> = std::result::Result<T, String>;
const MAGIC: &[u8; 16] = b"INF_APP_IMAGE_V1";
const FOOTER: usize = 16 + 8 + 64;
const CONFIG_CAP: usize = 32_768;
const CAP: usize = codec::MAX_BYTES + CONFIG_CAP + 4;
pub const HOST_MARKER: &str = concat!("INF_GUI_HOST_V2:", env!("CARGO_PKG_VERSION"));
pub const MAC_SLOT_MARK: &[u8] = b"INF_MAC_GUI_PAYLOAD_SLOT_V2!";
pub const MAC_SLOT_CAP: usize = CAP + 72;

pub fn host_name() -> &'static str {
    if cfg!(windows) {
        "inf-app-host.exe"
    } else {
        "inf-app-host"
    }
}

fn template(current: &Path) -> Result<std::path::PathBuf> {
    let path = current.with_file_name(host_name());
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.file_type().is_file() && meta.len() <= 128 * 1024 * 1024 => {
            let image = fs::read(&path).map_err(ioerr)?;
            if !image
                .windows(HOST_MARKER.len())
                .any(|w| w == HOST_MARKER.as_bytes())
            {
                return Err(
                    "desktop runtime version mismatch; rebuild or reinstall INFINITE".into(),
                );
            }
            Ok(path)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !cfg!(target_os = "macos") => {
            // Compatibility with development builds that only compile the CLI.
            Ok(current.to_path_buf())
        }
        _ => Err("missing or invalid inf-app-host; build all INFINITE binaries".into()),
    }
}

/// A Mach-O host contains a read-only payload slot inside its signed image.
/// Re-sign after patching it; never append bytes beyond the code signature.
#[cfg(target_os = "macos")]
fn build_macos(runtime: &Path, data: &[u8], output: &Path) -> Result<()> {
    let mut image = fs::read(runtime).map_err(ioerr)?;
    let mut offsets = image
        .windows(MAC_SLOT_MARK.len())
        .enumerate()
        .filter_map(|(i, w)| {
            let start = i + MAC_SLOT_MARK.len();
            (w == MAC_SLOT_MARK
                && image
                    .get(start..start + MAC_SLOT_CAP)
                    .is_some_and(|slot| slot.iter().all(|&b| b == 0)))
            .then_some(start)
        });
    let start = offsets.next().ok_or("macOS desktop payload slot missing")?;
    if offsets.next().is_some() {
        return Err("duplicate desktop payload slot".into());
    }
    image[start..start + 8].copy_from_slice(&(data.len() as u64).to_le_bytes());
    image[start + 8..start + 72].copy_from_slice(sha256(data).as_bytes());
    image[start + 72..start + 72 + data.len()].copy_from_slice(data);
    crate::native_image::publish(&image, output)
}

pub fn run_mac_slot(slot: &[u8], args: &[String]) -> Option<Result<String>> {
    if slot.len() != MAC_SLOT_CAP {
        return Some(Err("invalid desktop runtime slot".into()));
    }
    let len = u64::from_le_bytes(slot[..8].try_into().unwrap());
    if len == 0 {
        return None;
    }
    if len < 4 || len > CAP as u64 {
        return Some(Err("invalid application slot length".into()));
    }
    let bytes = &slot[72..72 + len as usize];
    if sha256(bytes).as_bytes() != &slot[8..72] {
        return Some(Err("application image checksum mismatch".into()));
    }
    Some(run(bytes, args))
}

fn ioerr(e: std::io::Error) -> String {
    e.to_string()
}

fn backend(module: Module, config: &ui_config::Config) -> Result<Backend> {
    let mut exports = vec![config.view.as_str()];
    for event in &config.events {
        if !exports.contains(&event.handler.as_str()) {
            exports.push(&event.handler);
        }
    }
    let backend = Backend::from_module(module, &exports).map_err(|e| e.to_string())?;
    ui_session::validate_signatures(&backend, &config.state, &config.view, &config.events)?;
    Ok(backend)
}

fn payload(module: &Module, config: &str) -> Result<Vec<u8>> {
    let cfg = ui_config::parse(config)?;
    let (module, _) = crate::optimizer::optimize(module).map_err(|e| e.to_string())?;
    let ir = codec::encode(&module)?;
    backend(module, &cfg)?; // Check signatures without invoking guest code.
    let mut data = Vec::with_capacity(4 + config.len() + ir.len());
    data.extend_from_slice(&(config.len() as u32).to_le_bytes());
    data.extend_from_slice(config.as_bytes());
    data.extend_from_slice(&ir);
    Ok(pack::pack(data))
}

fn decode(data: &[u8]) -> Result<(Backend, ui_config::Config)> {
    if data.len() < 4 || data.len() > CAP {
        return Err("invalid application image size".into());
    }
    let size = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
    if size > CONFIG_CAP || size > data.len() - 4 {
        return Err("invalid application config length".into());
    }
    let config = ui_config::parse(
        std::str::from_utf8(&data[4..4 + size]).map_err(|_| "invalid application config UTF-8")?,
    )?;
    let module = codec::decode(&data[4 + size..])?;
    Ok((backend(module, &config)?, config))
}

fn read_payload(file: &mut File) -> Result<Option<Vec<u8>>> {
    let len = file.metadata().map_err(ioerr)?.len();
    if len < FOOTER as u64 {
        return Ok(None);
    }
    file.seek(SeekFrom::End(-(FOOTER as i64))).map_err(ioerr)?;
    let mut footer = [0u8; FOOTER];
    file.read_exact(&mut footer).map_err(ioerr)?;
    if &footer[..16] != MAGIC {
        return Ok(None);
    }
    let size = u64::from_le_bytes(footer[16..24].try_into().unwrap());
    if size < 4 || size > CAP as u64 || size > len - FOOTER as u64 {
        return Err("invalid application image payload length".into());
    }
    let offset = len - FOOTER as u64 - size;
    file.seek(SeekFrom::Start(offset)).map_err(ioerr)?;
    let mut data = vec![0; size as usize];
    file.read_exact(&mut data).map_err(ioerr)?;
    if sha256(&data).as_bytes() != &footer[24..] {
        return Err("application image checksum mismatch".into());
    }
    Ok(Some(data))
}

/// Windows copies the precompiled CLI image, but desktop applications must
/// use the GUI subsystem. Patching only the validated PE optional header
/// preserves the runtime and leaves ordinary CLI executables unchanged.
#[cfg(not(target_os = "macos"))]
fn gui_pe(file: &mut File) -> Result<()> {
    let end = file.seek(SeekFrom::End(0)).map_err(ioerr)?;
    let mut dos = [0u8; 64];
    file.seek(SeekFrom::Start(0)).map_err(ioerr)?;
    file.read_exact(&mut dos).map_err(ioerr)?;
    if &dos[..2] != b"MZ" {
        return Err("invalid Windows runtime DOS header".into());
    }
    let pe = u64::from(u32::from_le_bytes(dos[60..64].try_into().unwrap()));
    if pe < 64 || pe.checked_add(24 + 70).is_none_or(|limit| limit > end) {
        return Err("invalid Windows runtime PE offset".into());
    }
    file.seek(SeekFrom::Start(pe)).map_err(ioerr)?;
    let mut header = [0u8; 24 + 70];
    file.read_exact(&mut header).map_err(ioerr)?;
    let optional_size = u64::from(u16::from_le_bytes(header[20..22].try_into().unwrap()));
    let magic = u16::from_le_bytes(header[24..26].try_into().unwrap());
    let subsystem = u16::from_le_bytes(header[92..94].try_into().unwrap());
    if &header[..4] != b"PE\0\0"
        || optional_size < 70
        || pe + 24 + optional_size > end
        || !matches!(magic, 0x10b | 0x20b)
        || !matches!(subsystem, 2 | 3)
    {
        return Err("invalid Windows executable optional header".into());
    }
    // Reset the optional PE checksum, then set IMAGE_SUBSYSTEM_WINDOWS_GUI.
    file.seek(SeekFrom::Start(pe + 24 + 64)).map_err(ioerr)?;
    file.write_all(&[0, 0, 0, 0, 2, 0]).map_err(ioerr)?;
    file.seek(SeekFrom::Start(end)).map_err(ioerr)?;
    Ok(())
}

/// Emit one executable on the current Windows/Linux host. No child compiler,
/// temp source, browser, runtime installation or GUI invocation is required.
pub fn build(module: &Module, config: &str, output: &Path) -> Result<()> {
    if !cfg!(any(
        target_os = "windows",
        target_os = "linux",
        target_os = "macos"
    )) {
        return Err("standalone native UI images are unsupported on this host".into());
    }
    let data = payload(module, config)?;
    let current = std::env::current_exe().map_err(ioerr)?;
    let runtime_path = template(&current)?;
    #[cfg(target_os = "macos")]
    {
        build_macos(&runtime_path, &data, output)
    }
    #[cfg(not(target_os = "macos"))]
    {
        build_overlay(&runtime_path, &data, output)
    }
}

#[cfg(not(target_os = "macos"))]
fn build_overlay(runtime_path: &Path, data: &[u8], output: &Path) -> Result<()> {
    let mut runtime = File::open(runtime_path).map_err(ioerr)?;
    if read_payload(&mut runtime)?.is_some() {
        return Err("cannot use an application as compiler".into());
    }
    runtime.seek(SeekFrom::Start(0)).map_err(ioerr)?;
    let permissions = runtime.metadata().map_err(ioerr)?.permissions();
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(ioerr)?;
    let result = (|| {
        std::io::copy(&mut runtime, &mut file).map_err(ioerr)?;
        if cfg!(windows) {
            gui_pe(&mut file)?;
        }
        file.write_all(data).map_err(ioerr)?;
        file.write_all(MAGIC).map_err(ioerr)?;
        file.write_all(&(data.len() as u64).to_le_bytes())
            .map_err(ioerr)?;
        file.write_all(sha256(data).as_bytes()).map_err(ioerr)?;
        file.sync_all().map_err(ioerr)?;
        drop(file);
        fs::set_permissions(output, permissions).map_err(ioerr)
    })();
    if result.is_err() {
        let _ = fs::remove_file(output);
    }
    result
}

fn run(data: &[u8], args: &[String]) -> Result<String> {
    let raw = pack::unpack(data, CAP)?;
    let (backend, config) = decode(&raw)?;
    let mut session =
        Session::from_backend(backend, config.state, &config.view, config.events, true)?;
    match args {
        [] => {
            crate::native_ui::run_with_window(&mut session, &config.window, false)?;
            Ok(String::new())
        }
        [flag] if flag == "--smoke" => {
            crate::native_ui::run_with_window(&mut session, &config.window, true)?;
            Ok("Native widget smoke passed\n".into())
        }
        [flag] if flag == "--describe" => {
            Ok(crate::native_ui::Form::with_window(&session, &config.window, "")?.describe())
        }
        [flag] if flag == "--tree" => Ok(session.text().to_owned()),
        [flag, rest @ ..]
            if matches!(
                flag.as_str(),
                "--event" | "--events" | "--events-tree" | "--smoke-events"
            ) =>
        {
            if rest.is_empty()
                || rest.len() > 128
                || rest.len() % 2 != 0
                || (flag == "--event" && rest.len() != 2)
            {
                return Err("expected event ID/value pairs".into());
            }
            for pair in rest.as_chunks::<2>().0 {
                session.dispatch(&pair[0], &pair[1])?;
            }
            match flag.as_str() {
                "--events-tree" => Ok(session.text().to_owned()),
                "--smoke-events" => {
                    crate::native_ui::run_with_window(&mut session, &config.window, true)?;
                    Ok("Native widget smoke passed\n".into())
                }
                _ => {
                    let form = crate::native_ui::Form::with_window(&session, &config.window, "")?;
                    Ok(form.describe())
                }
            }
        }
        _ => Err(
            "usage: app [--describe | --tree | --smoke | --event ID VALUE | --events ID VALUE ... | --events-tree ID VALUE ... | --smoke-events ID VALUE ...]".into(),
        ),
    }
}

pub fn embedded() -> Option<Result<String>> {
    let mut exe = File::open(std::env::current_exe().ok()?).ok()?;
    match read_payload(&mut exe) {
        Ok(Some(payload)) => Some(run(&payload, &std::env::args().skip(1).collect::<Vec<_>>())),
        Ok(None) => None,
        Err(error) => Some(Err(error)),
    }
}
