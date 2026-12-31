//! Direct x86-64 executable generation for ELF64 and PE32+. No assembler, linker, or
//! rustc is invoked by this backend. Only the explicitly supported scalar IR
//! subset is accepted; every other operation fails before creating a file.
use crate::{
    ast::{Op, Type},
    ir::{FunctionIr, Kind, Module},
    value::Value,
};
use std::{fs::OpenOptions, io::Write, path::Path};

#[path = "direct_pe.rs"]
mod pe;
#[path = "direct_runtime.rs"]
mod runtime;
#[path = "direct_runtime_windows.rs"]
mod windows_runtime;

const BASE: u64 = 0x400000;
const CODE_OFFSET: usize = 4096;
const MAX_INSTRUCTIONS: usize = 16_384;
const MAX_FUNCTION_INSTRUCTIONS: usize = 4096;
const MAX_LOCALS: usize = 512;

type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Copy)]
enum Location {
    Register(u8),
    Spill(usize),
}

// Whole-function live ranges: no two locals share one register. Allocate
// the three hottest slots, with stable slot-order tie breaking, and compact
// remaining stack spills. All three registers are private callee-saved.
fn allocate(function: &FunctionIr) -> (Vec<Location>, usize) {
    let mut counts = vec![0usize; function.locals.len()];
    counts[..function.params.len()].fill(1);
    for inst in &function.code {
        if let Kind::Load(slot) | Kind::Take(slot) | Kind::Store(slot) = &inst.kind {
            if let Some(count) = counts.get_mut(*slot) {
                *count += 1;
            }
        }
    }
    let mut order: Vec<_> = (0..counts.len()).collect();
    order.sort_by_key(|&slot| (std::cmp::Reverse(counts[slot]), slot));
    let mut locations = vec![Location::Spill(0); counts.len()];
    let mut assigned = vec![false; counts.len()];
    for (register, slot) in order
        .into_iter()
        .filter(|&slot| counts[slot] > 0)
        .take(3)
        .enumerate()
    {
        locations[slot] = Location::Register(register as u8);
        assigned[slot] = true;
    }
    let mut spills = 0;
    for (slot, location) in locations.iter_mut().enumerate() {
        if !assigned[slot] {
            *location = Location::Spill(spills);
            spills += 1;
        }
    }
    (locations, spills)
}

struct Runtime {
    code: &'static [u8],
    fail: usize,
    flush: usize,
    print_int: usize,
    print_bool: usize,
}

const LINUX: Runtime = Runtime {
    code: runtime::CODE,
    fail: runtime::FAIL,
    flush: runtime::FLUSH,
    print_int: runtime::PRINT_INT,
    print_bool: runtime::PRINT_BOOL,
};

const WINDOWS: Runtime = Runtime {
    code: windows_runtime::CODE,
    fail: windows_runtime::FAIL,
    flush: windows_runtime::FLUSH,
    print_int: windows_runtime::PRINT_INT,
    print_bool: windows_runtime::PRINT_BOOL,
};

struct Code {
    bytes: Vec<u8>,
    fail: usize,
}

impl Code {
    fn emit(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    fn i32(&mut self, n: i32) {
        self.emit(&n.to_le_bytes());
    }

    fn i64(&mut self, n: i64) {
        self.emit(&n.to_le_bytes());
    }

    fn position(&self) -> usize {
        self.bytes.len()
    }

    fn jump(&mut self, opcode: &[u8]) -> usize {
        self.emit(opcode);
        let at = self.position();
        self.i32(0);
        at
    }

    fn patch(&mut self, at: usize, target: usize) -> Result<()> {
        let offset = i32::try_from(target as i64 - (at + 4) as i64)
            .map_err(|_| "direct relocation exceeds rel32")?;
        self.bytes[at..at + 4].copy_from_slice(&offset.to_le_bytes());
        Ok(())
    }

    fn transfer(&mut self, opcode: &[u8], target: usize) -> Result<()> {
        let at = self.jump(opcode);
        self.patch(at, target)
    }

    fn fail_if(&mut self, opcode: &[u8]) -> Result<()> {
        self.transfer(opcode, self.fail)
    }

    fn stack_adjust(&mut self, subtract: bool, count: usize) {
        if count != 0 {
            self.emit(&[0x48, 0x81, if subtract { 0xec } else { 0xc4 }]);
            self.i32((count * 8) as i32);
        }
    }

    fn local(&mut self, location: Location, load: bool) {
        match location {
            Location::Register(0) => self.emit(if load {
                &[0x48, 0x89, 0xd8]
            } else {
                &[0x48, 0x89, 0xc3]
            }), // RBX
            Location::Register(1) => self.emit(if load {
                &[0x4c, 0x89, 0xd0]
            } else {
                &[0x49, 0x89, 0xc2]
            }), // R10
            Location::Register(2) => self.emit(if load {
                &[0x4c, 0x89, 0xd8]
            } else {
                &[0x49, 0x89, 0xc3]
            }), // R11
            Location::Register(_) => unreachable!("allocator register index"),
            Location::Spill(slot) => {
                self.emit(&[0x48, if load { 0x8b } else { 0x89 }, 0x85]);
                self.i32(-32 - 8 * slot as i32);
            }
        }
    }

    fn constant(&mut self, value: i64) {
        // Short sign-extended immediate when possible. Otherwise movabs.
        if let Ok(short) = i32::try_from(value) {
            self.emit(&[0x48, 0xc7, 0xc0]);
            self.i32(short);
        } else {
            self.emit(&[0x48, 0xb8]);
            self.i64(value);
        }
        self.emit(&[0x50]);
    }

    fn binary(&mut self, op: Op) -> Result<()> {
        self.emit(&[0x59, 0x58]); // right RCX, left RAX
        match op {
            Op::Add | Op::Sub | Op::Mul => {
                self.emit(match op {
                    Op::Add => &[0x48, 0x01, 0xc8],
                    Op::Sub => &[0x48, 0x29, 0xc8],
                    _ => &[0x48, 0x0f, 0xaf, 0xc1],
                });
                self.fail_if(&[0x0f, 0x80])?; // overflow
            }
            Op::Div | Op::Rem => {
                self.emit(&[0x48, 0x85, 0xc9]);
                self.fail_if(&[0x0f, 0x84])?;
                self.emit(&[0x48, 0x83, 0xf9, 0xff]);
                let safe = self.jump(&[0x0f, 0x85]);
                self.emit(&[0x48, 0xba]);
                self.i64(i64::MIN);
                self.emit(&[0x48, 0x39, 0xd0]);
                self.fail_if(&[0x0f, 0x84])?;
                self.patch(safe, self.position())?;
                self.emit(&[0x48, 0x99, 0x48, 0xf7, 0xf9]); // cqo; idiv rcx
                if op == Op::Rem {
                    self.emit(&[0x48, 0x89, 0xd0]);
                }
            }
            Op::And => self.emit(&[0x48, 0x21, 0xc8]),
            Op::Or => self.emit(&[0x48, 0x09, 0xc8]),
            _ => {
                let cc = match op {
                    Op::Eq => 0x94,
                    Op::Ne => 0x95,
                    Op::Lt => 0x9c,
                    Op::Le => 0x9e,
                    Op::Gt => 0x9f,
                    Op::Ge => 0x9d,
                    _ => return Err("unsupported direct comparison".into()),
                };
                self.emit(&[0x48, 0x39, 0xc8, 0x0f, cc, 0xc0, 0x48, 0x0f, 0xb6, 0xc0]);
            }
        }
        self.emit(&[0x50]);
        Ok(())
    }
}

fn scalar(ty: Type) -> bool {
    matches!(ty, Type::Int | Type::Bool | Type::Unit)
}

/// Compile verified scalar IR into a section-less ELF64 executable for Linux
/// x86-64. The private stack ABI passes scalar arguments left to right on the
/// stack, returns RAX, allocates RBX/R10/R11 to hot locals, and reserves
/// R12..R15 for buffer, length, depth, steps.
/// It is intentionally not the public System V C ABI.
pub fn emit_linux_x64(module: &Module) -> Result<Vec<u8>> {
    emit_x64(module, Target::LinuxX64)
}

/// Emit a console PE32+ executable using Kernel32 imports, without a linker.
pub fn emit_windows_x64(module: &Module) -> Result<Vec<u8>> {
    emit_x64(module, Target::WindowsX64)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    LinuxX64,
    WindowsX64,
    MacArm64,
}

impl Target {
    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "linux-x86_64" => Ok(Self::LinuxX64),
            "windows-x86_64" => Ok(Self::WindowsX64),
            "macos-aarch64" => Ok(Self::MacArm64),
            _ => Err("target must be linux-x86_64, windows-x86_64 or macos-aarch64".into()),
        }
    }

    pub fn host() -> Result<Self> {
        if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            Ok(Self::LinuxX64)
        } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            Ok(Self::WindowsX64)
        } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            Ok(Self::MacArm64)
        } else {
            Err("host unsupported; choose an explicit direct target".into())
        }
    }
}

fn emit_x64(module: &Module, target: Target) -> Result<Vec<u8>> {
    module.verify().map_err(|e| e.to_string())?;
    if !module.records.is_empty()
        || module.functions.len() > 512
        || module.functions.iter().any(|f| {
            f.locals.len() > MAX_LOCALS
                || f.code.len() > MAX_FUNCTION_INSTRUCTIONS
                || !scalar(f.result)
                || f.locals.iter().any(|ty| !scalar(*ty))
        })
        || module.functions.iter().map(|f| f.code.len()).sum::<usize>() > MAX_INSTRUCTIONS
    {
        return Err("direct backend supports only bounded int/bool/unit functions".into());
    }
    let layout = if target == Target::WindowsX64 {
        WINDOWS
    } else {
        LINUX
    };
    let mut code = Code {
        bytes: layout.code.to_vec(),
        fail: layout.fail,
    };
    let entry = code.position();
    // Windows uses a zero-filled writable section rather than jumping
    // over the Windows stack guard page. Linux keeps the buffer on stack.
    let buffer_patch = if target == Target::WindowsX64 {
        code.emit(&[0x4c, 0x8d, 0x25]); // lea r12,[rip+disp32]
        let at = code.position();
        code.i32(0);
        Some(at)
    } else {
        code.emit(&[0x48, 0x81, 0xec]);
        code.i32(1_048_576);
        code.emit(&[0x49, 0x89, 0xe4]);
        None
    };
    code.emit(&[0x45, 0x31, 0xed]);
    code.emit(&[0x41, 0xbe]);
    code.i32(64);
    code.emit(&[0x41, 0xbf]);
    code.i32(200_000);
    let main = module
        .functions
        .iter()
        .position(|f| f.name == "main")
        .ok_or("missing main")?;
    let entry_call = code.jump(&[0xe8]);
    let mut calls = vec![(entry_call, main)];
    code.transfer(&[0xe9], layout.flush)?;
    let mut functions = Vec::new();
    for f in &module.functions {
        functions.push(code.position());
        code.emit(&[0x49, 0xff, 0xce]); // decrement remaining depth
        code.fail_if(&[0x0f, 0x88])?;
        code.emit(&[0x55, 0x48, 0x89, 0xe5]); // push rbp; mov rbp,rsp
                                              // Save private callee-preserved registers below RBP.
        code.emit(&[0x53, 0x41, 0x52, 0x41, 0x53]);
        let (locations, spills) = allocate(f);
        code.stack_adjust(true, spills);
        for (slot, &location) in locations.iter().take(f.params.len()).enumerate() {
            code.emit(&[0x48, 0x8b, 0x85]);
            code.i32((16 + 8 * (f.params.len() - 1 - slot)) as i32);
            code.local(location, false);
        }
        let mut labels = Vec::new();
        let mut branches = Vec::new();
        for inst in &f.code {
            labels.push(code.position());
            code.emit(&[0x49, 0xff, 0xcf]); // decrement remaining steps
            code.fail_if(&[0x0f, 0x88])?;
            let unsupported = || {
                format!(
                    "direct backend unsupported IR at {}:{}",
                    inst.span.line, inst.span.column
                )
            };
            match &inst.kind {
                Kind::Push(Value::Int(n)) => code.constant(*n),
                Kind::Push(Value::Bool(v)) => code.constant(i64::from(*v)),
                Kind::Push(Value::Unit) => code.constant(0),
                Kind::Load(slot) | Kind::Take(slot) if *slot < f.locals.len() => {
                    code.local(locations[*slot], true);
                    code.emit(&[0x50]);
                }
                Kind::Store(slot) if *slot < f.locals.len() => {
                    code.emit(&[0x58]);
                    code.local(locations[*slot], false);
                }
                Kind::Neg(Type::Int) => {
                    code.emit(&[0x58, 0x48, 0xf7, 0xd8]);
                    code.fail_if(&[0x0f, 0x80])?;
                    code.emit(&[0x50]);
                }
                Kind::Not => code.emit(&[0x58, 0x48, 0x83, 0xf0, 0x01, 0x50]),
                Kind::Binary(op, ty, result) if scalar(*ty) && scalar(*result) => {
                    code.binary(*op)?;
                }
                Kind::Call(name, params, result) => {
                    let target = module
                        .functions
                        .iter()
                        .position(|g| &g.name == name && &g.params == params && g.result == *result)
                        .ok_or_else(unsupported)?;
                    calls.push((code.jump(&[0xe8]), target));
                    code.stack_adjust(false, params.len());
                    code.emit(&[0x50]);
                }
                Kind::Jump(target) => branches.push((code.jump(&[0xe9]), *target)),
                Kind::BranchFalse(target) => {
                    code.emit(&[0x58, 0x48, 0x85, 0xc0]);
                    branches.push((code.jump(&[0x0f, 0x84]), *target));
                }
                Kind::Print(ty @ (Type::Int | Type::Bool)) => {
                    code.emit(&[0x58]);
                    code.transfer(
                        &[0xe8],
                        if *ty == Type::Bool {
                            layout.print_bool
                        } else {
                            layout.print_int
                        },
                    )?;
                }
                Kind::Drop(ty) if scalar(*ty) => code.emit(&[0x58]),
                Kind::Return(ty) if scalar(*ty) => {
                    code.emit(&[0x58, 0x49, 0xff, 0xc6]);
                    // Discard spills and restore all callee-preserved registers.
                    code.emit(&[
                        0x48, 0x8d, 0x65, 0xe8, 0x41, 0x5b, 0x41, 0x5a, 0x5b, 0xc9, 0xc3,
                    ]);
                }
                Kind::Unreachable => code.transfer(&[0xe9], layout.fail)?,
                _ => return Err(unsupported()),
            }
        }
        code.transfer(&[0xe9], layout.fail)?;
        for (at, target) in branches {
            code.patch(at, *labels.get(target).ok_or("invalid branch target")?)?;
        }
    }
    for (at, target) in calls {
        code.patch(at, functions[target])?;
    }
    if let Some(at) = buffer_patch {
        pe::image(code.bytes, entry, at, layout.code.len())
    } else {
        elf(code.bytes, entry)
    }
}

fn word(image: &mut [u8], offset: usize, value: u16) {
    image[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn dword(image: &mut [u8], offset: usize, value: u32) {
    image[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn qword(image: &mut [u8], offset: usize, value: u64) {
    image[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
}

fn elf(code: Vec<u8>, entry: usize) -> Result<Vec<u8>> {
    let size = CODE_OFFSET
        .checked_add(code.len())
        .ok_or("image overflow")?;
    let mut image = vec![0; CODE_OFFSET];
    image[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
    word(&mut image, 16, 2); // ET_EXEC
    word(&mut image, 18, 62); // EM_X86_64
    dword(&mut image, 20, 1);
    qword(&mut image, 24, BASE + CODE_OFFSET as u64 + entry as u64);
    qword(&mut image, 32, 64);
    word(&mut image, 52, 64);
    word(&mut image, 54, 56);
    word(&mut image, 56, 2);
    // Read/execute load segment; no writable executable pages.
    dword(&mut image, 64, 1);
    dword(&mut image, 68, 5);
    qword(&mut image, 80, BASE);
    qword(&mut image, 88, BASE);
    qword(&mut image, 96, size as u64);
    qword(&mut image, 104, size as u64);
    qword(&mut image, 112, 4096);
    // PT_GNU_STACK, RW, not executable.
    dword(&mut image, 120, 0x6474e551);
    dword(&mut image, 124, 6);
    qword(&mut image, 168, 16);
    image.extend_from_slice(&code);
    Ok(image)
}

/// Write only a complete supported image. Refuse existing output.
pub fn build(module: &Module, output: &Path) -> Result<()> {
    build_target(module, output, Target::LinuxX64)
}

pub fn build_target(module: &Module, output: &Path, target: Target) -> Result<()> {
    let image = match target {
        Target::LinuxX64 => emit_linux_x64(module)?,
        Target::WindowsX64 => emit_windows_x64(module)?,
        Target::MacArm64 => return crate::direct_arm::build_macos(module, output),
    };
    write_image(&image, output)
}

pub(crate) fn write_image(image: &[u8], output: &Path) -> Result<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    if std::fs::symlink_metadata(output).is_ok() {
        return Err("direct output already exists".into());
    }
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let temporary = parent.join(format!(
        ".inf-native-{}-{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o755);
    }
    let mut file = options.open(&temporary).map_err(|e| e.to_string())?;
    let written = file.write_all(image).and_then(|()| file.sync_all());
    // Publish only after the complete image is synced and the writable
    // handle closed. The exclusive hard link cannot replace an existing file.
    drop(file);
    let result = written.and_then(|()| std::fs::hard_link(&temporary, output));
    let _ = std::fs::remove_file(&temporary);
    result.map_err(|e| e.to_string())
}
