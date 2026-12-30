//! Minimal PE32+ writer. The x86-64 code already contains resolved internal
//! branches. Only the small Kernel32 import table and buffer reference need
//! image relocations.
const TEXT_RVA: usize = 0x1000;
const FILE_ALIGN: usize = 0x200;
const PAGE: usize = 0x1000;
const BUFFER: usize = 1_048_576;

fn align(n: usize, a: usize) -> usize {
    n.div_ceil(a) * a
}

fn u16_at(b: &mut [u8], at: usize, n: u16) {
    b[at..at + 2].copy_from_slice(&n.to_le_bytes());
}

fn u32_at(b: &mut [u8], at: usize, n: usize) {
    b[at..at + 4].copy_from_slice(&(n as u32).to_le_bytes());
}

fn u64_at(b: &mut [u8], at: usize, n: u64) {
    b[at..at + 8].copy_from_slice(&n.to_le_bytes());
}

fn relative(b: &mut [u8], at: usize, target_rva: usize) -> Result<(), String> {
    let delta = i32::try_from(target_rva as i64 - (TEXT_RVA + at + 4) as i64)
        .map_err(|_| "PE rel32 overflow")?;
    b[at..at + 4].copy_from_slice(&delta.to_le_bytes());
    Ok(())
}

struct Section {
    name: &'static [u8],
    virtual_size: usize,
    rva: usize,
    raw_size: usize,
    raw_offset: usize,
    flags: usize,
}

impl Section {
    fn write(&self, bytes: &mut [u8], at: usize) {
        bytes[at..at + self.name.len()].copy_from_slice(self.name);
        u32_at(bytes, at + 8, self.virtual_size);
        u32_at(bytes, at + 12, self.rva);
        u32_at(bytes, at + 16, self.raw_size);
        u32_at(bytes, at + 20, self.raw_offset);
        u32_at(bytes, at + 36, self.flags);
    }
}

/// Emit a fixed-base position-independent console image with RX code, RW
/// import/zero-filled data, NX-compatible flags and no external linker.
pub fn image(
    mut code: Vec<u8>,
    entry: usize,
    buffer_patch: usize,
    helper_len: usize,
) -> Result<Vec<u8>, String> {
    let text_raw = align(code.len(), FILE_ALIGN);
    let idata_rva = align(TEXT_RVA + code.len(), PAGE);
    let bss_rva = idata_rva + PAGE;
    let iat_offset = 72;
    let ilt_offset = 40;
    let dll_offset = 104;
    let mut idata = vec![0u8; FILE_ALIGN];
    let dll = b"KERNEL32.dll\0";
    idata[dll_offset..dll_offset + dll.len()].copy_from_slice(dll);
    let names = ["GetStdHandle", "WriteFile", "ExitProcess"];
    let mut name_offset = align(dll_offset + dll.len(), 2);
    for (index, name) in names.iter().enumerate() {
        let addr = idata_rva + name_offset;
        u64_at(&mut idata, ilt_offset + index * 8, addr as u64);
        u64_at(&mut idata, iat_offset + index * 8, addr as u64);
        idata[name_offset + 2..name_offset + 2 + name.len()]
            .copy_from_slice(name.as_bytes());
        name_offset = align(name_offset + 2 + name.len() + 1, 2);
    }
    u32_at(&mut idata, 0, idata_rva + ilt_offset);
    u32_at(&mut idata, 12, idata_rva + dll_offset);
    u32_at(&mut idata, 16, idata_rva + iat_offset);

    for (index, marker) in [0x13572461u32, 0x13572462, 0x13572463].iter().enumerate() {
        let needle = marker.to_le_bytes();
        let positions: Vec<_> = code[..helper_len]
            .windows(4)
            .enumerate()
            .filter_map(|(at, bytes)| (bytes == needle).then_some(at))
            .collect();
        if positions.len() != 2 {
            return Err("invalid Windows runtime import relocation".into());
        }
        for at in positions {
            relative(&mut code, at, idata_rva + iat_offset + index * 8)?;
        }
    }
    relative(&mut code, buffer_patch, bss_rva)?;
    let mut bytes = vec![0; FILE_ALIGN];
    bytes[..2].copy_from_slice(b"MZ");
    u32_at(&mut bytes, 0x3c, 0x80);
    bytes[0x80..0x84].copy_from_slice(b"PE\0\0");
    let coff = 0x84;
    u16_at(&mut bytes, coff, 0x8664);
    u16_at(&mut bytes, coff + 2, 3);
    u16_at(&mut bytes, coff + 16, 240);
    u16_at(&mut bytes, coff + 18, 0x0023);
    let opt = coff + 20;
    u16_at(&mut bytes, opt, 0x20b);
    u32_at(&mut bytes, opt + 4, text_raw);
    u32_at(&mut bytes, opt + 8, FILE_ALIGN);
    u32_at(&mut bytes, opt + 12, BUFFER);
    u32_at(&mut bytes, opt + 16, TEXT_RVA + entry);
    u32_at(&mut bytes, opt + 20, TEXT_RVA);
    u64_at(&mut bytes, opt + 24, 0x140000000);
    u32_at(&mut bytes, opt + 32, PAGE);
    u32_at(&mut bytes, opt + 36, FILE_ALIGN);
    u16_at(&mut bytes, opt + 40, 6);
    u16_at(&mut bytes, opt + 48, 6);
    u32_at(&mut bytes, opt + 56, bss_rva + BUFFER);
    u32_at(&mut bytes, opt + 60, FILE_ALIGN);
    u16_at(&mut bytes, opt + 68, 3); // Windows console
    u16_at(&mut bytes, opt + 70, 0x0100); // NX-compatible
    u64_at(&mut bytes, opt + 72, 8 * 1024 * 1024);
    // Commit bounded stack up front to avoid crossing a guard page on a
    // large generated frame without the platform stack-probe helper.
    u64_at(&mut bytes, opt + 80, 8 * 1024 * 1024);
    u64_at(&mut bytes, opt + 88, 1024 * 1024);
    u64_at(&mut bytes, opt + 96, 4096);
    u32_at(&mut bytes, opt + 108, 16);
    u32_at(&mut bytes, opt + 120, idata_rva);
    u32_at(&mut bytes, opt + 124, 40);
    u32_at(&mut bytes, opt + 208, idata_rva + iat_offset);
    u32_at(&mut bytes, opt + 212, 32);
    let sections = [
        Section {
            name: b".text",
            virtual_size: code.len(),
            rva: TEXT_RVA,
            raw_size: text_raw,
            raw_offset: FILE_ALIGN,
            flags: 0x60000020,
        },
        Section {
            name: b".idata",
            virtual_size: FILE_ALIGN,
            rva: idata_rva,
            raw_size: FILE_ALIGN,
            raw_offset: FILE_ALIGN + text_raw,
            flags: 0xc0000040,
        },
        Section {
            name: b".bss",
            virtual_size: BUFFER,
            rva: bss_rva,
            raw_size: 0,
            raw_offset: 0,
            flags: 0xc0000080,
        },
    ];
    for (i, section) in sections.iter().enumerate() {
        section.write(&mut bytes, opt + 240 + i * 40);
    }
    bytes.extend_from_slice(&code);
    bytes.resize(FILE_ALIGN + text_raw, 0);
    bytes.extend_from_slice(&idata);
    Ok(bytes)
}
