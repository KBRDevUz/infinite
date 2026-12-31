//! Host-native runtime-assisted AOT. Each verified IR instruction has an
//! actual executable machine block. Blocks use a private checked value ABI
//! and tail-dispatch to the next native block, without the VM dispatch loop
//! or a source compiler. The installed CLI supplies the precompiled runtime.
use crate::{direct::Target, ir::Module};
use std::path::Path;

#[path = "native_image_ir.rs"]
pub(crate) mod codec;

type Result<T> = std::result::Result<T, String>;
const CODE_CAP: usize = 1_048_576;
const DATA_CAP: usize = codec::MAX_BYTES + 8;
const MARK: usize = 32;
const CODE_MARK: &[u8; MARK] = b"INF_NATIVE_CODE_SLOT_V1_7A92F01!";
const DATA_MARK: &[u8; MARK] = b"INF_NATIVE_DATA_SLOT_V1_43E2C90!";
const BLOCK: usize = 32;
const FIRST: usize = 64;
const EPILOGUE: usize = 32;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
std::arch::global_asm!(
    ".text",
    ".p2align 4",
    ".globl inf_native_code_slot",
    "inf_native_code_slot:",
    ".ascii \"INF_NATIVE_CODE_SLOT_V1_7A92F01!\"",
    ".zero 1048576",
    ".section .rodata",
    ".p2align 4",
    ".globl inf_native_data_slot",
    "inf_native_data_slot:",
    ".ascii \"INF_NATIVE_DATA_SLOT_V1_43E2C90!\"",
    ".zero 2097160",
);
#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
std::arch::global_asm!(
    ".text",
    ".p2align 4",
    ".globl inf_native_code_slot",
    "inf_native_code_slot:",
    ".ascii \"INF_NATIVE_CODE_SLOT_V1_7A92F01!\"",
    ".zero 1048576",
    ".section .rdata,\"dr\"",
    ".p2align 4",
    ".globl inf_native_data_slot",
    "inf_native_data_slot:",
    ".ascii \"INF_NATIVE_DATA_SLOT_V1_43E2C90!\"",
    ".zero 2097160",
);
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
std::arch::global_asm!(
    ".section __TEXT,__text,regular,pure_instructions",
    ".p2align 4",
    ".globl _inf_native_code_slot",
    "_inf_native_code_slot:",
    ".ascii \"INF_NATIVE_CODE_SLOT_V1_7A92F01!\"",
    ".zero 1048576",
    ".section __TEXT,__const",
    ".p2align 4",
    ".globl _inf_native_data_slot",
    "_inf_native_data_slot:",
    ".ascii \"INF_NATIVE_DATA_SLOT_V1_43E2C90!\"",
    ".zero 2097160",
);

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64"),
    all(target_os = "macos", target_arch = "aarch64")
))]
unsafe extern "C" {
    static inf_native_code_slot: [u8; MARK + CODE_CAP];
    static inf_native_data_slot: [u8; MARK + DATA_CAP];
}

struct Plan {
    code: Vec<u8>,
    starts: Vec<usize>,
}
impl Plan {
    fn new(module: &Module, target: Target) -> Result<Self> {
        module.verify().map_err(|e| e.to_string())?;
        let mut starts = Vec::with_capacity(module.functions.len());
        let mut count = 0usize;
        for f in &module.functions {
            starts.push(count);
            count = count
                .checked_add(f.code.len())
                .ok_or("native image code overflow")?;
        }
        if count == 0 || count > codec::MAX_INSTRUCTIONS {
            return Err("native block count exceeded".into());
        }
        let main = module
            .functions
            .iter()
            .position(|f| f.name == "main")
            .ok_or("missing native main")?;
        let start = FIRST + starts[main] * BLOCK;
        let code = if target == Target::MacArm64 {
            arm(count, start)?
        } else {
            x64(count, start, target == Target::WindowsX64)?
        };
        if code.len() > CODE_CAP {
            return Err("native image code capacity exceeded".into());
        }
        Ok(Self { code, starts })
    }
    fn index(&self, (function, pc): (usize, usize)) -> Option<usize> {
        let id = self.starts.get(function)?.checked_add(pc)?;
        let end = self
            .starts
            .get(function + 1)
            .copied()
            .unwrap_or((self.code.len() - FIRST) / BLOCK);
        (id < end).then_some(id)
    }
}

fn relative(at: usize, target: usize) -> Result<[u8; 4]> {
    Ok(i32::try_from(target as i64 - (at + 4) as i64)
        .map_err(|_| "native branch overflow")?
        .to_le_bytes())
}
fn x64(count: usize, start: usize, windows: bool) -> Result<Vec<u8>> {
    let mut code = vec![0x90; FIRST + count * BLOCK];
    // CET landing point, save private context/callback registers. SysV stack
    // alignment or Win64 alignment plus 32-byte shadow space.
    let mut entry = vec![
        0xf3,
        0x0f,
        0x1e,
        0xfa,
        0x41,
        0x54,
        0x41,
        0x55,
        0x48,
        0x83,
        0xec,
        if windows { 40 } else { 8 },
    ];
    entry.extend_from_slice(if windows {
        &[0x49, 0x89, 0xcc, 0x49, 0x89, 0xd5]
    } else {
        &[0x49, 0x89, 0xfc, 0x49, 0x89, 0xf5]
    });
    entry.push(0xe9);
    entry.extend_from_slice(&relative(entry.len(), start)?);
    code[..entry.len()].copy_from_slice(&entry);
    let exit = [
        0x48,
        0x83,
        0xc4,
        if windows { 40 } else { 8 },
        0x41,
        0x5d,
        0x41,
        0x5c,
        0xc3,
    ];
    code[EPILOGUE..EPILOGUE + exit.len()].copy_from_slice(&exit);
    for id in 0..count {
        let at = FIRST + id * BLOCK;
        let mut b = vec![0xf3, 0x0f, 0x1e, 0xfa];
        b.extend_from_slice(if windows {
            &[0x4c, 0x89, 0xe1, 0xba]
        } else {
            &[0x4c, 0x89, 0xe7, 0xbe]
        });
        b.extend_from_slice(&(id as u32).to_le_bytes());
        b.extend_from_slice(&[0x41, 0xff, 0xd5, 0x48, 0x85, 0xc0, 0x0f, 0x84]);
        b.extend_from_slice(&relative(at + b.len(), EPILOGUE)?);
        b.extend_from_slice(&[0xff, 0xe0]);
        code[at..at + b.len()].copy_from_slice(&b);
    }
    Ok(code)
}
fn bits_branch(at: usize, target: usize, bits: u32) -> Result<u32> {
    let delta = (target as i64 - at as i64) / 4;
    if !(-(1i64 << (bits - 1))..(1i64 << (bits - 1))).contains(&delta) {
        return Err("native ARM branch overflow".into());
    }
    Ok(delta as u32 & ((1 << bits) - 1))
}
fn words(bytes: &mut [u8], at: usize, ins: &[u32]) {
    for (i, w) in ins.iter().enumerate() {
        bytes[at + i * 4..at + i * 4 + 4].copy_from_slice(&w.to_le_bytes());
    }
}
fn arm(count: usize, start: usize) -> Result<Vec<u8>> {
    let mut code = vec![0; FIRST + count * BLOCK];
    for chunk in code.as_chunks_mut::<4>().0 {
        chunk.copy_from_slice(&0xd503201fu32.to_le_bytes());
    }
    words(
        &mut code,
        0,
        &[
            0xd503245f,
            0xa9bf53f3,
            0xa9bf7bfd,
            0xaa0003f3,
            0xaa0103f4,
            0x14000000 | bits_branch(20, start, 26)?,
        ],
    );
    words(&mut code, EPILOGUE, &[0xa8c17bfd, 0xa8c153f3, 0xd65f03c0]);
    for id in 0..count {
        let at = FIRST + id * BLOCK;
        words(
            &mut code,
            at,
            &[
                0xd50324df,
                0xaa1303e0,
                0x52800001 | ((id as u32) << 5),
                0xd63f0280,
                0xb4000000 | (bits_branch(at + 16, EPILOGUE, 19)? << 5),
                0xd61f0000,
            ],
        );
    }
    Ok(code)
}

fn locate(image: &[u8], mark: &[u8; MARK], capacity: usize) -> Result<usize> {
    let mut offsets = image.windows(MARK).enumerate().filter_map(|(i, bytes)| {
        (bytes == mark
            && image
                .get(i + MARK..i + MARK + capacity)
                .is_some_and(|slot| slot.iter().all(|b| *b == 0)))
        .then_some(i + MARK)
    });
    let slot = offsets
        .next()
        .ok_or("installed CLI lacks an empty native image slot")?;
    if offsets.next().is_some() {
        return Err("ambiguous native image slot".into());
    }
    Ok(slot)
}

/// Compile and embed a full typed IR and machine blocks in a copy of the host
/// runtime executable. No compiler or assembler is invoked per application.
/// macOS re-signs the modified binary ad hoc with its platform signing tool.
pub fn build(module: &Module, output: &Path) -> Result<()> {
    let plan = Plan::new(module, Target::host()?)?;
    let payload = codec::encode(module)?;
    let runtime = std::env::current_exe().map_err(|e| e.to_string())?;
    if std::fs::metadata(&runtime)
        .map_err(|e| e.to_string())?
        .len()
        > 134_217_728
    {
        return Err("installed runtime executable exceeds 128 MiB".into());
    }
    let mut image = std::fs::read(runtime).map_err(|e| e.to_string())?;
    let code = locate(&image, CODE_MARK, CODE_CAP)?;
    let data = locate(&image, DATA_MARK, DATA_CAP)?;
    image[code..code + plan.code.len()].copy_from_slice(&plan.code);
    image[data..data + 4].copy_from_slice(&(payload.len() as u32).to_le_bytes());
    image[data + 4..data + 8].copy_from_slice(&(plan.code.len() as u32).to_le_bytes());
    image[data + 8..data + 8 + payload.len()].copy_from_slice(&payload);
    publish(&image, output)
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn publish(image: &[u8], output: &Path) -> Result<()> {
    crate::direct::write_image(image, output)
}

#[cfg(target_os = "macos")]
pub(crate) fn publish(image: &[u8], output: &Path) -> Result<()> {
    use std::{
        fs,
        process::Command,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let parent = std::env::temp_dir().join(format!(
        "inf-native-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&parent).map_err(|e| e.to_string())?;
    let temp = parent.join("program");
    let result = (|| {
        crate::direct::write_image(image, &temp)?;
        let signed = Command::new("/usr/bin/codesign")
            .args(["--force", "--sign", "-", "--timestamp=none"])
            .arg(&temp)
            .output()
            .map_err(|e| e.to_string())?;
        if !signed.status.success() {
            return Err(format!(
                "native image signing failed: {}",
                String::from_utf8_lossy(&signed.stderr)
            ));
        }
        let verify = Command::new("/usr/bin/codesign")
            .args(["--verify", "--strict"])
            .arg(&temp)
            .output()
            .map_err(|e| e.to_string())?;
        if !verify.status.success() {
            return Err("native image signature verification failed".into());
        }
        crate::direct::write_image(&fs::read(&temp).map_err(|e| e.to_string())?, output)
    })();
    let _ = fs::remove_dir_all(parent);
    result
}

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64"),
    all(target_os = "macos", target_arch = "aarch64")
))]
struct Run<'a> {
    machine: crate::vm::Machine<'a>,
    plan: &'a Plan,
    base: usize,
    result: Option<Result<String>>,
}

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64"),
    all(target_os = "macos", target_arch = "aarch64")
))]
extern "C" fn dispatch(raw: *mut std::ffi::c_void, id: u32) -> usize {
    // The only caller is the validated generated trampoline. It passes the
    // same unique live context pointer; no guest pointer crosses this ABI.
    let state = unsafe { &mut *raw.cast::<Run<'_>>() };
    let execution =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<Option<usize>> {
            let current = state
                .machine
                .position()
                .and_then(|x| state.plan.index(x))
                .ok_or("invalid native block position")?;
            if current != id as usize {
                return Err("native block ABI mismatch".into());
            }
            if let Some((_, output)) = state.machine.step().map_err(|e| e.to_string())? {
                state.result = Some(Ok(output));
                return Ok(None);
            }
            let next = state
                .machine
                .position()
                .and_then(|x| state.plan.index(x))
                .ok_or("invalid native continuation")?;
            Ok(Some(state.base + FIRST + next * BLOCK))
        }));
    match execution {
        Ok(Ok(Some(address))) => address,
        Ok(Ok(None)) => 0,
        Ok(Err(error)) => {
            state.result = Some(Err(error));
            0
        }
        Err(_) => {
            state.result = Some(Err("native runtime trapped".into()));
            0
        }
    }
}

/// Detect an embedded program before normal CLI argument handling. The entire
/// generated machine-code region is compared against a canonical re-emission
/// from the decoded, verified IR before entering its executable mapping.
#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64"),
    all(target_os = "macos", target_arch = "aarch64")
))]
pub fn embedded() -> Option<Result<String>> {
    // Linker-defined read-only regions have their declared lengths. No write
    // or dynamically executable mapping is performed at runtime.
    let data = unsafe { &inf_native_data_slot };
    let code = unsafe { &inf_native_code_slot };
    if data[MARK..MARK + 8].iter().all(|b| *b == 0) {
        return None;
    }
    Some((|| {
        if &data[..MARK] != DATA_MARK || &code[..MARK] != CODE_MARK {
            return Err("native image marker mismatch".into());
        }
        let size = u32::from_le_bytes(data[MARK..MARK + 4].try_into().unwrap()) as usize;
        let code_len = u32::from_le_bytes(data[MARK + 4..MARK + 8].try_into().unwrap()) as usize;
        if size == 0 || size > codec::MAX_BYTES || code_len == 0 || code_len > CODE_CAP {
            return Err("native image lengths invalid".into());
        }
        let module = codec::decode(&data[MARK + 8..MARK + 8 + size])?;
        let plan = Plan::new(&module, Target::host()?)?;
        if plan.code.len() != code_len || code[MARK..MARK + code_len] != plan.code {
            return Err("native image machine code does not match verified IR".into());
        }
        let base = code[MARK..].as_ptr();
        let mut state = Run {
            machine: crate::vm::Machine::new(&module, "main", Vec::new())
                .map_err(|e| e.to_string())?,
            plan: &plan,
            base: base as usize,
            result: None,
        };
        type Callback = extern "C" fn(*mut std::ffi::c_void, u32) -> usize;
        type Entry = unsafe extern "C" fn(*mut std::ffi::c_void, Callback);
        // The validated bytes are mapped RX by the OS executable loader, with
        // prologue/epilogue for the exact host ABI and bounded continuation ids.
        let entry: Entry = unsafe { std::mem::transmute(base) };
        unsafe { entry((&mut state as *mut Run<'_>).cast(), dispatch) };
        state
            .result
            .unwrap_or_else(|| Err("native program exited without result".into()))
    })())
}

#[cfg(not(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64"),
    all(target_os = "macos", target_arch = "aarch64")
)))]
pub fn embedded() -> Option<Result<String>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn image_ir_is_bounded_and_round_trips() {
        let module = crate::ir::compile(
            "fn main() { let x = [1.0,2.0]; print(x); print(try {1/0} catch {42}); }",
        )
        .unwrap();
        let payload = codec::encode(&module).unwrap();
        let decoded = codec::decode(&payload).unwrap();
        assert_eq!(module.dump(), decoded.dump());
        for n in 0..payload.len() {
            assert!(codec::decode(&payload[..n]).is_err());
        }
        let mut trailing = payload;
        trailing.push(1);
        assert!(codec::decode(&trailing).is_err());
        for target in [Target::LinuxX64, Target::WindowsX64, Target::MacArm64] {
            let plan = Plan::new(&module, target).unwrap();
            assert_eq!(
                plan.code.len(),
                FIRST + BLOCK * module.functions.iter().map(|f| f.code.len()).sum::<usize>()
            );
        }
    }
}
