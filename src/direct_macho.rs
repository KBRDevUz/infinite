//! Mach-O 64-bit relocatable object writer and host system linker boundary.
//! No source-language compiler is launched.
use std::path::Path;

fn align(n: usize, a: usize) -> usize {
    n.div_ceil(a) * a
}

fn dword(b: &mut [u8], at: usize, n: usize) {
    b[at..at + 4].copy_from_slice(&(n as u32).to_le_bytes());
}

fn qword(b: &mut [u8], at: usize, n: usize) {
    b[at..at + 8].copy_from_slice(&(n as u64).to_le_bytes());
}

pub fn object(words: &[u32], imports: &[(usize, u32)], entry: usize) -> Result<Vec<u8>, String> {
    let code_size = words.len() * 4;
    let command_size = 152 + 24 + 24;
    let text_offset = align(32 + command_size, 16);
    let reloc_offset = align(text_offset + code_size, 8);
    let symbol_offset = reloc_offset + imports.len() * 8;
    let string_offset = symbol_offset + 3 * 16;
    let strings = b"\0_main\0_write\0_exit\0";
    let mut image = vec![0; string_offset + strings.len()];
    dword(&mut image, 0, 0xfeedfacf);
    dword(&mut image, 4, 0x0100000c); // ARM64
    dword(&mut image, 12, 1); // MH_OBJECT
    dword(&mut image, 16, 3);
    dword(&mut image, 20, command_size);
    let seg = 32;
    dword(&mut image, seg, 0x19);
    dword(&mut image, seg + 4, 152);
    qword(&mut image, seg + 32, code_size);
    qword(&mut image, seg + 40, text_offset);
    qword(&mut image, seg + 48, code_size);
    dword(&mut image, seg + 56, 7);
    dword(&mut image, seg + 60, 7);
    dword(&mut image, seg + 64, 1);
    let section = seg + 72;
    image[section..section + 6].copy_from_slice(b"__text");
    image[section + 16..section + 22].copy_from_slice(b"__TEXT");
    qword(&mut image, section + 40, code_size);
    dword(&mut image, section + 48, text_offset);
    dword(&mut image, section + 52, 2);
    dword(&mut image, section + 56, reloc_offset);
    dword(&mut image, section + 60, imports.len());
    dword(&mut image, section + 64, 0x80000400);
    let sym = seg + 152;
    dword(&mut image, sym, 2); // LC_SYMTAB
    dword(&mut image, sym + 4, 24);
    dword(&mut image, sym + 8, symbol_offset);
    dword(&mut image, sym + 12, 3);
    dword(&mut image, sym + 16, string_offset);
    dword(&mut image, sym + 20, strings.len());
    let version = sym + 24;
    dword(&mut image, version, 0x32); // LC_BUILD_VERSION
    dword(&mut image, version + 4, 24);
    dword(&mut image, version + 8, 1); // macOS
    dword(&mut image, version + 12, 0x000b0000);
    dword(&mut image, version + 16, 0x000b0000);
    for (index, word) in words.iter().enumerate() {
        image[text_offset + index * 4..text_offset + index * 4 + 4]
            .copy_from_slice(&word.to_le_bytes());
    }
    // ARM64_RELOC_BRANCH26 extern pcrel length=2. Descending address order.
    for (i, &(at, index)) in imports.iter().rev().enumerate() {
        if at >= code_size || !at.is_multiple_of(4) || !(1..=2).contains(&index) {
            return Err("invalid ARM import relocation".into());
        }
        dword(&mut image, reloc_offset + i * 8, at);
        dword(
            &mut image,
            reloc_offset + i * 8 + 4,
            0x2d000000 | index as usize,
        );
    }
    for (index, name) in [1, 7, 14].iter().enumerate() {
        let at = symbol_offset + index * 16;
        dword(&mut image, at, *name);
        image[at + 4] = if index == 0 { 0x0f } else { 1 };
        image[at + 5] = if index == 0 { 1 } else { 0 };
        if index == 0 {
            qword(&mut image, at + 8, entry);
        }
    }
    image[string_offset..].copy_from_slice(strings);
    Ok(image)
}

#[cfg(target_os = "macos")]
pub fn link(object: &[u8], output: &Path) -> Result<(), String> {
    use std::{
        fs,
        process::Command,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    if output.exists() || fs::symlink_metadata(output).is_ok() {
        return Err("direct output already exists".into());
    }
    let path = std::env::temp_dir().join(format!(
        "inf-arm-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&path).map_err(|e| e.to_string())?;
    let temp = Temp(path);
    let obj = temp.0.join("program.o");
    let exe = temp.0.join("program");
    fs::write(&obj, object).map_err(|e| e.to_string())?;
    let sdk = Command::new("/usr/bin/xcrun")
        .args(["--sdk", "macosx", "--show-sdk-path"])
        .output()
        .map_err(|e| e.to_string())?;
    if !sdk.status.success() {
        return Err("macOS SDK required for platform linkage".into());
    }
    let sdk = String::from_utf8(sdk.stdout).map_err(|e| e.to_string())?;
    let result = Command::new("/usr/bin/ld")
        .args([
            "-arch",
            "arm64",
            "-platform_version",
            "macos",
            "11.0",
            "11.0",
            "-syslibroot",
        ])
        .arg(sdk.trim())
        .args(["-e", "_main", "-lSystem", "-o"])
        .arg(&exe)
        .arg(&obj)
        .output()
        .map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err(format!(
            "Apple linker: {}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    let bytes = fs::read(&exe).map_err(|e| e.to_string())?;
    // Preserve the platform linker's executable/signature and refuse overwrite.
    crate::direct::write_image(&bytes, output)
}

#[cfg(not(target_os = "macos"))]
pub fn link(_object: &[u8], _output: &Path) -> Result<(), String> {
    Err("macOS executable linkage requires a macOS host and platform SDK; use emit-direct-object to cross-emit machine code".into())
}
