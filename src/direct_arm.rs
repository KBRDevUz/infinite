//! AArch64 scalar machine code and Mach-O object generation. The host Apple
//! linker supplies dyld imports and the required platform executable metadata;
//! it receives machine code only, never generated Rust or other source.
use crate::{
    ast::{Op, Type},
    ir::{Kind, Module},
    value::Value,
};
use std::path::Path;

type Result<T> = std::result::Result<T, String>;
const FP: u32 = 29;
const SP: u32 = 31;
const ZR: u32 = 31;
const OUT: u32 = 22;
const LEN: u32 = 23;
const DEPTH: u32 = 24;
const STEPS: u32 = 25;

#[derive(Clone, Copy)]
enum Branch {
    B,
    Bl,
    Cond(u32),
}

struct Code {
    words: Vec<u32>,
    imports: Vec<(usize, u32)>,
    fail: usize,
}

impl Code {
    fn pos(&self) -> usize {
        self.words.len()
    }

    fn ins(&mut self, word: u32) {
        self.words.push(word);
    }

    fn reg(&mut self, base: u32, dst: u32, a: u32, b: u32) {
        self.ins(base | (b << 16) | (a << 5) | dst);
    }

    fn mov(&mut self, dst: u32, src: u32) {
        self.reg(0xaa000000, dst, ZR, src);
    }

    fn imm(&mut self, dst: u32, value: u64) {
        self.ins(0xd2800000 | (((value & 0xffff) as u32) << 5) | dst);
        for index in 1..4 {
            let part = ((value >> (16 * index)) & 0xffff) as u32;
            if part != 0 {
                self.ins(0xf2800000 | (index << 21) | (part << 5) | dst);
            }
        }
    }

    fn addi(&mut self, base: u32, dst: u32, src: u32, amount: u32) {
        let (shift, imm) = if amount == 4096 { (1, 1) } else { (0, amount) };
        assert!(imm < 4096);
        self.ins(base | (shift << 22) | (imm << 10) | (src << 5) | dst);
    }

    fn cmp(&mut self, a: u32, b: u32) {
        self.reg(0xeb000000, ZR, a, b);
    }

    fn cmp_zero(&mut self, a: u32) {
        self.addi(0xf1000000, ZR, a, 0);
    }

    fn push(&mut self, reg: u32) {
        self.ins(0xf81f0fe0 | reg); // str Xt,[sp,#-16]!
    }

    fn pop(&mut self, reg: u32) {
        self.ins(0xf84107e0 | reg); // ldr Xt,[sp],#16
    }

    fn load(&mut self, dst: u32, base: u32, offset: u32) {
        self.ins(0xf9400000 | ((offset / 8) << 10) | (base << 5) | dst);
    }

    fn store(&mut self, src: u32, base: u32, offset: u32) {
        self.ins(0xf9000000 | ((offset / 8) << 10) | (base << 5) | src);
    }

    fn byte(&mut self, load: bool, reg: u32, base: u32) {
        self.ins((if load { 0x39400000 } else { 0x39000000 }) | (base << 5) | reg);
    }

    fn reserve(&mut self, kind: Branch) -> usize {
        let at = self.pos();
        self.ins(match kind {
            Branch::B => 0x14000000,
            Branch::Bl => 0x94000000,
            Branch::Cond(cond) => 0x54000000 | cond,
        });
        at
    }

    fn patch(&mut self, at: usize, target: usize, kind: Branch) -> Result<()> {
        let delta = target as i64 - at as i64;
        self.words[at] = match kind {
            Branch::B | Branch::Bl if (-(1 << 25)..(1 << 25)).contains(&delta) => {
                (if matches!(kind, Branch::Bl) {
                    0x94000000
                } else {
                    0x14000000
                }) | ((delta as u32) & 0x03ffffff)
            }
            Branch::Cond(cond) if (-(1 << 18)..(1 << 18)).contains(&delta) => {
                0x54000000 | (((delta as u32) & 0x7ffff) << 5) | cond
            }
            _ => return Err("AArch64 branch range exceeded".into()),
        };
        Ok(())
    }

    fn jump(&mut self, target: usize, kind: Branch) -> Result<()> {
        let at = self.reserve(kind);
        self.patch(at, target, kind)
    }

    fn check(&mut self, cond: u32) -> Result<()> {
        // A short inverted conditional skips a long branch to the failure
        // routine, so code size cannot exceed a conditional branch range.
        let at = self.reserve(Branch::Cond(cond ^ 1));
        self.jump(self.fail, Branch::B)?;
        self.patch(at, self.pos(), Branch::Cond(cond ^ 1))
    }

    fn import(&mut self, index: u32) {
        let at = self.reserve(Branch::Bl);
        self.imports.push((at * 4, index));
    }

    fn stack_words(&mut self, count: usize, subtract: bool) {
        let mut amount = count * 16;
        let base = if subtract { 0xd1000000 } else { 0x91000000 };
        while amount >= 4096 {
            self.addi(base, SP, SP, 4096);
            // Probe every reserved page before skipping another page.
            if subtract {
                self.store(ZR, SP, 0);
            }
            amount -= 4096;
        }
        if amount != 0 {
            self.addi(base, SP, SP, amount as u32);
        }
    }

    fn local(&mut self, slot: usize, load: bool) {
        // Three callee-saved local registers; all later slots spill.
        if slot < 3 {
            let reg = 19 + slot as u32;
            if load {
                self.mov(0, reg);
            } else {
                self.mov(reg, 0);
            }
        } else {
            self.imm(9, 32 + 16 * (slot as u64 - 2));
            self.reg(0xcb000000, 9, FP, 9);
            if load {
                self.load(0, 9, 0);
            } else {
                self.store(0, 9, 0);
            }
        }
    }

    fn binary(&mut self, op: Op) -> Result<()> {
        self.pop(1);
        self.pop(0);
        match op {
            Op::Add | Op::Sub => {
                self.reg(
                    if op == Op::Add {
                        0xab000000
                    } else {
                        0xeb000000
                    },
                    0,
                    0,
                    1,
                );
                self.check(6)?; // VS
            }
            Op::Mul => {
                self.reg(0x9b407c00, 2, 0, 1); // smulh
                self.reg(0x9b007c00, 0, 0, 1); // mul
                self.ins(0x937ffc03); // asr x3,x0,#63
                self.cmp(2, 3);
                self.check(1)?;
            }
            Op::Div | Op::Rem => {
                self.cmp_zero(1);
                self.check(0)?;
                self.imm(2, u64::MAX);
                self.cmp(1, 2);
                let skip = self.reserve(Branch::Cond(1));
                self.imm(2, i64::MIN as u64);
                self.cmp(0, 2);
                self.check(0)?;
                self.patch(skip, self.pos(), Branch::Cond(1))?;
                self.reg(0x9ac00c00, 2, 0, 1);
                if op == Op::Rem {
                    self.ins(0x9b018040); // msub x0,x2,x1,x0
                } else {
                    self.mov(0, 2);
                }
            }
            Op::And => self.reg(0x8a000000, 0, 0, 1),
            Op::Or => self.reg(0xaa000000, 0, 0, 1),
            _ => {
                let cond = match op {
                    Op::Eq => 0,
                    Op::Ne => 1,
                    Op::Lt => 11,
                    Op::Le => 13,
                    Op::Gt => 12,
                    Op::Ge => 10,
                    _ => return Err("unsupported ARM comparison".into()),
                };
                self.cmp(0, 1);
                self.ins(0x9a9f07e0 | ((cond ^ 1) << 12)); // cset x0,cond
            }
        }
        self.push(0);
        Ok(())
    }
}

fn scalar(t: Type) -> bool {
    matches!(t, Type::Int | Type::Bool | Type::Unit)
}

fn emit(module: &Module) -> Result<(Code, usize)> {
    module.verify().map_err(|e| e.to_string())?;
    if !module.records.is_empty()
        || module.functions.len() > 512
        || module.functions.iter().any(|f| {
            f.locals.len() > 512
                || f.code.len() > 4096
                || !scalar(f.result)
                || f.locals.iter().any(|t| !scalar(*t))
        })
        || module.functions.iter().map(|f| f.code.len()).sum::<usize>() > 16384
    {
        return Err("ARM backend accepts only bounded int/bool/unit functions".into());
    }
    let mut c = Code {
        words: Vec::new(),
        imports: Vec::new(),
        fail: 0,
    };
    // Fatal helper. The private ABI never returns after a failure.
    let message = b"INFINITE native execution failed (arithmetic or resource limit)\n";
    c.stack_words(message.len().div_ceil(16), true);
    for (index, chunk) in message.chunks(8).enumerate() {
        let mut word = [0u8; 8];
        word[..chunk.len()].copy_from_slice(chunk);
        c.imm(9, u64::from_le_bytes(word));
        c.store(9, SP, (index * 8) as u32);
    }
    c.imm(0, 2);
    c.addi(0x91000000, 1, SP, 0);
    c.imm(2, message.len() as u64);
    c.import(1); // _write
    c.imm(0, 1);
    c.import(2); // _exit
    c.ins(0xd4200000); // brk

    let flush = c.pos();
    let write_loop = c.pos();
    c.cmp_zero(LEN);
    let done = c.reserve(Branch::Cond(0));
    c.imm(0, 1);
    c.mov(1, OUT);
    c.mov(2, LEN);
    c.import(1);
    c.cmp_zero(0);
    c.check(13)?;
    c.cmp(0, LEN);
    c.check(8)?;
    c.reg(0x8b000000, OUT, OUT, 0);
    c.reg(0xcb000000, LEN, LEN, 0);
    c.jump(write_loop, Branch::B)?;
    c.patch(done, c.pos(), Branch::Cond(0))?;
    c.imm(0, 0);
    c.import(2);
    c.ins(0xd4200000);

    // Integer printing: signed magnitude, reverse decimal digits (including
    // i64::MIN), append to bounded buffer only. No external dependencies.
    let print_int = c.pos();
    c.stack_words(2, true);
    c.addi(0x91000000, 1, SP, 31);
    c.imm(3, 10);
    c.byte(false, 3, 1);
    c.mov(4, 1);
    c.imm(5, 0);
    c.cmp_zero(0);
    let positive = c.reserve(Branch::Cond(10));
    c.imm(5, 1);
    c.reg(0xcb000000, 0, ZR, 0);
    c.patch(positive, c.pos(), Branch::Cond(10))?;
    c.imm(6, 10);
    let digit = c.pos();
    c.reg(0x9ac00800, 2, 0, 6); // udiv x2,x0,x6
    c.ins(0x9b068043); // msub x3,x2,x6,x0
    c.addi(0x91000000, 3, 3, 48);
    c.addi(0xd1000000, 1, 1, 1);
    c.byte(false, 3, 1);
    c.mov(0, 2);
    c.cmp_zero(0);
    c.jump(digit, Branch::Cond(1))?;
    c.cmp_zero(5);
    let unsigned = c.reserve(Branch::Cond(0));
    c.addi(0xd1000000, 1, 1, 1);
    c.imm(3, 45);
    c.byte(false, 3, 1);
    c.patch(unsigned, c.pos(), Branch::Cond(0))?;
    c.reg(0xcb000000, 2, 4, 1);
    c.addi(0x91000000, 2, 2, 1);
    // Append common path; stack contains the 32-byte temporary.
    let append = c.pos();
    c.reg(0x8b000000, 3, LEN, 2);
    c.imm(5, 1_048_576);
    c.cmp(3, 5);
    c.check(8)?;
    c.reg(0x8b000000, 4, OUT, LEN);
    c.mov(LEN, 3);
    let copy = c.pos();
    c.byte(true, 5, 1);
    c.byte(false, 5, 4);
    c.addi(0x91000000, 1, 1, 1);
    c.addi(0x91000000, 4, 4, 1);
    c.addi(0xf1000000, 2, 2, 1);
    c.jump(copy, Branch::Cond(1))?;
    c.stack_words(2, false);
    c.ins(0xd65f03c0);

    let print_bool = c.pos();
    c.stack_words(2, true);
    c.cmp_zero(0);
    let false_case = c.reserve(Branch::Cond(0));
    c.imm(3, u64::from_le_bytes(*b"true\n\0\0\0"));
    c.store(3, SP, 0);
    c.imm(2, 5);
    let ready = c.reserve(Branch::B);
    c.patch(false_case, c.pos(), Branch::Cond(0))?;
    c.imm(3, u64::from_le_bytes(*b"false\n\0\0"));
    c.store(3, SP, 0);
    c.imm(2, 6);
    c.patch(ready, c.pos(), Branch::B)?;
    c.addi(0x91000000, 1, SP, 0);
    c.jump(append, Branch::B)?;

    let entry = c.pos();
    // The platform enters _main with a valid stack and libc available.
    // Reserve a 1 MiB buffer with explicit page probes.
    c.imm(9, 256);
    let probe = c.pos();
    c.addi(0xd1000000, SP, SP, 4096);
    c.store(ZR, SP, 0);
    c.addi(0xf1000000, 9, 9, 1);
    c.jump(probe, Branch::Cond(1))?;
    c.addi(0x91000000, OUT, SP, 0);
    c.imm(LEN, 0);
    c.imm(DEPTH, 64);
    c.imm(STEPS, 200000);
    let main = module
        .functions
        .iter()
        .position(|f| f.name == "main")
        .ok_or("missing main")?;
    let mut calls = vec![(c.reserve(Branch::Bl), main)];
    c.jump(flush, Branch::B)?;
    let mut functions = Vec::new();

    for f in &module.functions {
        functions.push(c.pos());
        c.addi(0xf1000000, DEPTH, DEPTH, 1);
        c.check(4)?;
        c.ins(0xa9bf7bfd); // stp fp,lr,[sp,#-16]!
        c.addi(0x91000000, FP, SP, 0);
        c.ins(0xa9bf53f3); // stp x19,x20,[sp,#-16]!
        c.ins(0xa9bf7ff5); // stp x21,xzr,[sp,#-16]!
        c.stack_words(f.locals.len().saturating_sub(3), true);
        for slot in 0..f.params.len() {
            c.load(0, FP, (16 + (f.params.len() - 1 - slot) * 16) as u32);
            c.local(slot, false);
        }
        let mut labels = Vec::new();
        let mut branches = Vec::new();
        for inst in &f.code {
            labels.push(c.pos());
            c.addi(0xf1000000, STEPS, STEPS, 1);
            c.check(4)?;
            let unsupported = || {
                format!(
                    "direct ARM unsupported IR at {}:{}",
                    inst.span.line, inst.span.column
                )
            };
            match &inst.kind {
                Kind::Push(Value::Int(n)) => {
                    c.imm(0, *n as u64);
                    c.push(0);
                }
                Kind::Push(Value::Bool(v)) => {
                    c.imm(0, u64::from(*v));
                    c.push(0);
                }
                Kind::Push(Value::Unit) => {
                    c.imm(0, 0);
                    c.push(0);
                }
                Kind::Load(slot) | Kind::Take(slot) if *slot < f.locals.len() => {
                    c.local(*slot, true);
                    c.push(0);
                }
                Kind::Store(slot) if *slot < f.locals.len() => {
                    c.pop(0);
                    c.local(*slot, false);
                }
                Kind::Neg(Type::Int) => {
                    c.pop(0);
                    c.reg(0xeb000000, 0, ZR, 0);
                    c.check(6)?;
                    c.push(0);
                }
                Kind::Not => {
                    c.pop(0);
                    c.imm(1, 1);
                    c.reg(0xca000000, 0, 0, 1);
                    c.push(0);
                }
                Kind::Binary(op, ty, result) if scalar(*ty) && scalar(*result) => c.binary(*op)?,
                Kind::Call(name, params, result) => {
                    let target = module
                        .functions
                        .iter()
                        .position(|g| &g.name == name && &g.params == params && g.result == *result)
                        .ok_or_else(unsupported)?;
                    calls.push((c.reserve(Branch::Bl), target));
                    c.stack_words(params.len(), false);
                    c.push(0);
                }
                Kind::Jump(target) => branches.push((c.reserve(Branch::B), *target, Branch::B)),
                Kind::BranchFalse(target) => {
                    c.pop(0);
                    c.cmp_zero(0);
                    let skip = c.reserve(Branch::Cond(1));
                    branches.push((c.reserve(Branch::B), *target, Branch::B));
                    c.patch(skip, c.pos(), Branch::Cond(1))?;
                }
                Kind::Print(ty @ (Type::Int | Type::Bool)) => {
                    c.pop(0);
                    c.jump(
                        if *ty == Type::Bool {
                            print_bool
                        } else {
                            print_int
                        },
                        Branch::Bl,
                    )?;
                }
                Kind::Drop(ty) if scalar(*ty) => c.pop(0),
                Kind::Return(ty) if scalar(*ty) => {
                    c.pop(0);
                    c.addi(0x91000000, DEPTH, DEPTH, 1);
                    c.addi(0xd1000000, SP, FP, 32);
                    c.ins(0xa8c17ff5); // ldp x21,xzr,[sp],#16
                    c.ins(0xa8c153f3);
                    c.ins(0xa8c17bfd);
                    c.ins(0xd65f03c0);
                }
                Kind::Unreachable => c.jump(c.fail, Branch::B)?,
                _ => return Err(unsupported()),
            }
        }
        c.jump(c.fail, Branch::B)?;
        for (at, target, kind) in branches {
            c.patch(
                at,
                *labels.get(target).ok_or("invalid ARM branch target")?,
                kind,
            )?;
        }
    }
    for (at, target) in calls {
        c.patch(at, functions[target], Branch::Bl)?;
    }
    Ok((c, entry * 4))
}

#[path = "direct_macho.rs"]
mod macho;

pub fn emit_macos_object(module: &Module) -> Result<Vec<u8>> {
    let (code, entry) = emit(module)?;
    macho::object(&code.words, &code.imports, entry)
}

pub fn build_macos(module: &Module, output: &Path) -> Result<()> {
    let object = emit_macos_object(module)?;
    macho::link(&object, output)
}
