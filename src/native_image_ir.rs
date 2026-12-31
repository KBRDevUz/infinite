//! Bounded, versioned encoding of compiler-produced concrete IR. The executable
//! decodes and independently verifies the module before any machine-code call.
use crate::{
    ast::{ArrayOp, Op, RecordDef, Span, Type},
    ir::{FunctionIr, Instruction, Kind, Module},
    value::Value,
};

pub const MAX_BYTES: usize = 2_097_152;
const MAX_FUNCTIONS: usize = 512;
const MAX_LOCALS: usize = 512;
pub const MAX_INSTRUCTIONS: usize = 16_384;
type Result<T> = std::result::Result<T, String>;
const OPS: [Op; 13] = [
    Op::Add,
    Op::Sub,
    Op::Mul,
    Op::Div,
    Op::Rem,
    Op::Eq,
    Op::Ne,
    Op::Lt,
    Op::Le,
    Op::Gt,
    Op::Ge,
    Op::And,
    Op::Or,
];

struct Writer(Vec<u8>);
impl Writer {
    fn byte(&mut self, n: u8) {
        self.0.push(n);
    }
    fn n(&mut self, n: usize) -> Result<()> {
        let n = u32::try_from(n).map_err(|_| "IR integer too large")?;
        self.0.extend_from_slice(&n.to_le_bytes());
        Ok(())
    }
    fn word(&mut self, n: u64) {
        self.0.extend_from_slice(&n.to_le_bytes());
    }
    fn text(&mut self, s: &str) -> Result<()> {
        self.n(s.len())?;
        if self.0.len().saturating_add(s.len()) > MAX_BYTES {
            return Err("native IR payload too large".into());
        }
        self.0.extend_from_slice(s.as_bytes());
        Ok(())
    }
    fn ty(&mut self, t: Type) -> Result<()> {
        match t {
            Type::Int => self.byte(0),
            Type::Float => self.byte(1),
            Type::Bool => self.byte(2),
            Type::String => self.byte(3),
            Type::Floats => self.byte(4),
            Type::BigInt => self.byte(5),
            Type::Decimal => self.byte(6),
            Type::Matrix => self.byte(7),
            Type::Rational => self.byte(8),
            Type::Complex => self.byte(9),
            Type::Unit => self.byte(10),
            Type::Array(s) => {
                self.byte(11);
                self.ty(s.ty())?;
            }
            Type::Record(id) => {
                self.byte(12);
                self.n(id as usize)?;
            }
            _ => return Err("nonconcrete type in native image".into()),
        }
        Ok(())
    }
    fn types(&mut self, ts: &[Type]) -> Result<()> {
        self.n(ts.len())?;
        for t in ts {
            self.ty(*t)?;
        }
        Ok(())
    }
    fn value(&mut self, v: &Value) -> Result<()> {
        self.ty(v.ty())?;
        match v {
            Value::Int(n) => self.word(*n as u64),
            Value::Float(n) => self.word(n.to_bits()),
            Value::Bool(b) => self.byte(u8::from(*b)),
            Value::String(s) => self.text(s)?,
            Value::Floats(v) => {
                self.n(v.len())?;
                for n in v.iter() {
                    self.word(n.to_bits());
                }
            }
            Value::Unit => {}
            _ => {
                return Err(
                    "native IR literals must use language constructors for rich values".into(),
                )
            }
        }
        Ok(())
    }
    fn instruction(&mut self, i: &Instruction) -> Result<()> {
        self.n(i.span.line)?;
        self.n(i.span.column)?;
        match &i.kind {
            Kind::Push(v) => {
                self.byte(0);
                self.value(v)?;
            }
            Kind::Load(n) => {
                self.byte(1);
                self.n(*n)?;
            }
            Kind::Take(n) => {
                self.byte(2);
                self.n(*n)?;
            }
            Kind::Store(n) => {
                self.byte(3);
                self.n(*n)?;
            }
            Kind::Neg(t) => {
                self.byte(4);
                self.ty(*t)?;
            }
            Kind::Not => self.byte(5),
            Kind::Binary(op, a, b) => {
                self.byte(6);
                self.byte(OPS.iter().position(|x| x == op).ok_or("invalid operator")? as u8);
                self.ty(*a)?;
                self.ty(*b)?;
            }
            Kind::Vector(n) => {
                self.byte(7);
                self.n(*n)?;
            }
            Kind::Array(op, t, n) => {
                self.byte(8);
                self.byte(
                    ArrayOp::ALL
                        .iter()
                        .position(|x| x == op)
                        .ok_or("invalid array operator")? as u8,
                );
                self.ty(t.ty())?;
                self.n(*n)?;
            }
            Kind::RecordNew(id) => {
                self.byte(9);
                self.n(*id as usize)?;
            }
            Kind::RecordGet(id, n) => {
                self.byte(10);
                self.n(*id as usize)?;
                self.n(*n)?;
            }
            Kind::RecordSet(id, n) => {
                self.byte(11);
                self.n(*id as usize)?;
                self.n(*n)?;
            }
            Kind::Call(name, ts, t) => {
                self.byte(12);
                self.text(name)?;
                self.types(ts)?;
                self.ty(*t)?;
            }
            Kind::Jump(n) => {
                self.byte(13);
                self.n(*n)?;
            }
            Kind::BranchFalse(n) => {
                self.byte(14);
                self.n(*n)?;
            }
            Kind::BeginCatch(n, b) => {
                self.byte(15);
                self.n(*n)?;
                self.byte(u8::from(*b));
            }
            Kind::EndCatch => self.byte(16),
            Kind::Print(t) => {
                self.byte(17);
                self.ty(*t)?;
            }
            Kind::Throw => self.byte(18),
            Kind::Drop(t) => {
                self.byte(19);
                self.ty(*t)?;
            }
            Kind::Return(t) => {
                self.byte(20);
                self.ty(*t)?;
            }
            Kind::Unreachable => self.byte(21),
        }
        Ok(())
    }
}

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n).ok_or("truncated native IR")?;
        self.0 = b;
        Ok(a)
    }
    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn n(&mut self, max: usize) -> Result<usize> {
        let n = u32::from_le_bytes(self.take(4)?.try_into().unwrap()) as usize;
        if n > max {
            return Err("native IR length or index limit exceeded".into());
        }
        Ok(n)
    }
    fn word(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn boolean(&mut self) -> Result<bool> {
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err("invalid native IR bool".into()),
        }
    }
    fn text(&mut self, max: usize) -> Result<String> {
        let n = self.n(max)?;
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| "invalid UTF-8 in native IR".into())
    }
    fn scalar(&mut self) -> Result<crate::ast::Scalar> {
        let tag = self.byte()?;
        scalar_type(tag)
            .and_then(Type::scalar)
            .ok_or("invalid native IR scalar".into())
    }
    fn ty(&mut self) -> Result<Type> {
        let tag = self.byte()?;
        match tag {
            10 => Ok(Type::Unit),
            11 => Ok(Type::Array(self.scalar()?)),
            12 => Ok(Type::Record(self.n(127)? as u32)),
            _ => scalar_type(tag).ok_or("invalid native IR type".into()),
        }
    }
    fn types(&mut self) -> Result<Vec<Type>> {
        let len = self.n(MAX_LOCALS)?;
        (0..len).map(|_| self.ty()).collect()
    }
    fn value(&mut self) -> Result<Value> {
        Ok(match self.ty()? {
            Type::Int => Value::Int(self.word()? as i64),
            Type::Float => {
                let v = f64::from_bits(self.word()?);
                if !v.is_finite() {
                    return Err("nonfinite native IR literal".into());
                }
                Value::Float(v)
            }
            Type::Bool => Value::Bool(self.boolean()?),
            Type::String => Value::String(self.text(1_048_576)?.into()),
            Type::Floats => {
                let n = self.n(4096)?;
                let mut values = Vec::with_capacity(n);
                for _ in 0..n {
                    let v = f64::from_bits(self.word()?);
                    if !v.is_finite() {
                        return Err("nonfinite native IR vector".into());
                    }
                    values.push(v);
                }
                Value::Floats(values.into())
            }
            Type::Unit => Value::Unit,
            _ => return Err("invalid native IR literal type".into()),
        })
    }
    fn instruction(&mut self) -> Result<Instruction> {
        let span = Span {
            line: self.n(u32::MAX as usize)?,
            column: self.n(u32::MAX as usize)?,
        };
        let kind = match self.byte()? {
            0 => Kind::Push(self.value()?),
            1 => Kind::Load(self.n(MAX_LOCALS)?),
            2 => Kind::Take(self.n(MAX_LOCALS)?),
            3 => Kind::Store(self.n(MAX_LOCALS)?),
            4 => Kind::Neg(self.ty()?),
            5 => Kind::Not,
            6 => Kind::Binary(
                *OPS.get(self.byte()? as usize)
                    .ok_or("invalid native IR operator")?,
                self.ty()?,
                self.ty()?,
            ),
            7 => Kind::Vector(self.n(4096)?),
            8 => Kind::Array(
                *ArrayOp::ALL
                    .get(self.byte()? as usize)
                    .ok_or("invalid native IR array operator")?,
                self.scalar()?,
                self.n(4096)?,
            ),
            9 => Kind::RecordNew(self.n(127)? as u32),
            10 => Kind::RecordGet(self.n(127)? as u32, self.n(7)?),
            11 => Kind::RecordSet(self.n(127)? as u32, self.n(7)?),
            12 => Kind::Call(self.text(4096)?, self.types()?, self.ty()?),
            13 => Kind::Jump(self.n(MAX_INSTRUCTIONS)?),
            14 => Kind::BranchFalse(self.n(MAX_INSTRUCTIONS)?),
            15 => Kind::BeginCatch(self.n(MAX_INSTRUCTIONS)?, self.boolean()?),
            16 => Kind::EndCatch,
            17 => Kind::Print(self.ty()?),
            18 => Kind::Throw,
            19 => Kind::Drop(self.ty()?),
            20 => Kind::Return(self.ty()?),
            21 => Kind::Unreachable,
            _ => return Err("unknown native IR instruction".into()),
        };
        Ok(Instruction { span, kind })
    }
}

fn scalar_type(tag: u8) -> Option<Type> {
    [
        Type::Int,
        Type::Float,
        Type::Bool,
        Type::String,
        Type::Floats,
        Type::BigInt,
        Type::Decimal,
        Type::Matrix,
        Type::Rational,
        Type::Complex,
    ]
    .get(tag as usize)
    .copied()
}

pub fn encode(module: &Module) -> Result<Vec<u8>> {
    module.verify().map_err(|e| e.to_string())?;
    if module.functions.len() > MAX_FUNCTIONS
        || module
            .functions
            .iter()
            .any(|f| f.locals.len() > MAX_LOCALS || f.code.len() > MAX_INSTRUCTIONS)
        || module.functions.iter().map(|f| f.code.len()).sum::<usize>() > MAX_INSTRUCTIONS
    {
        return Err("native IR capacity exceeded".into());
    }
    let mut w = Writer(b"INFIR01\0".to_vec());
    w.n(module.records.len())?;
    for r in &module.records {
        w.text(&r.name)?;
        w.n(r.fields.len())?;
        for (name, ty) in &r.fields {
            w.text(name)?;
            w.ty(*ty)?;
        }
    }
    w.n(module.functions.len())?;
    for f in &module.functions {
        w.text(&f.name)?;
        w.types(&f.params)?;
        w.ty(f.result)?;
        w.types(&f.locals)?;
        w.n(f.local_names.len())?;
        for n in &f.local_names {
            w.text(n)?;
        }
        w.n(f.code.len())?;
        for inst in &f.code {
            w.instruction(inst)?;
        }
        if w.0.len() > MAX_BYTES {
            return Err("native IR payload too large".into());
        }
    }
    Ok(w.0)
}

pub fn decode(bytes: &[u8]) -> Result<Module> {
    if bytes.len() > MAX_BYTES {
        return Err("native IR payload too large".into());
    }
    let mut r = Reader(bytes);
    if r.take(8)? != b"INFIR01\0" {
        return Err("native IR format mismatch".into());
    }
    let mut records = Vec::new();
    for _ in 0..r.n(128)? {
        let name = r.text(4096)?;
        let mut fields = Vec::new();
        for _ in 0..r.n(8)? {
            fields.push((r.text(4096)?, r.ty()?));
        }
        records.push(RecordDef { name, fields });
    }
    let mut functions = Vec::new();
    let mut total = 0;
    for _ in 0..r.n(MAX_FUNCTIONS)? {
        let name = r.text(4096)?;
        let params = r.types()?;
        let result = r.ty()?;
        let locals = r.types()?;
        let mut local_names = Vec::new();
        for _ in 0..r.n(MAX_LOCALS)? {
            local_names.push(r.text(4096)?);
        }
        if locals.len() != local_names.len() {
            return Err("native IR local name count mismatch".into());
        }
        let count = r.n(MAX_INSTRUCTIONS)?;
        total += count;
        if total > MAX_INSTRUCTIONS {
            return Err("native IR instruction capacity exceeded".into());
        }
        let code = (0..count)
            .map(|_| r.instruction())
            .collect::<Result<Vec<_>>>()?;
        functions.push(FunctionIr {
            name,
            params,
            result,
            locals,
            local_names,
            code,
        });
    }
    if !r.0.is_empty() {
        return Err("trailing native IR bytes".into());
    }
    let module = Module { functions, records };
    module.verify().map_err(|e| e.to_string())?;
    Ok(module)
}
