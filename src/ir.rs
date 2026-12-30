//! Checked, typed stack IR. This is a compiler intermediate representation,
//! not an executable native backend.
use crate::{ast::*, stdlib, value::Value};
use std::collections::{HashMap, VecDeque};

#[derive(Clone, Debug)]
pub struct Module {
    pub functions: Vec<FunctionIr>,
    pub records: Vec<RecordDef>,
}

#[derive(Clone, Debug)]
pub struct FunctionIr {
    pub name: String,
    pub params: Vec<Type>,
    pub result: Type,
    pub locals: Vec<Type>,
    pub local_names: Vec<String>,
    pub code: Vec<Instruction>,
}

#[derive(Clone, Debug)]
pub struct Instruction {
    pub span: Span,
    pub kind: Kind,
}

#[derive(Clone, Debug)]
pub enum Kind {
    Push(Value),
    Load(usize),
    Take(usize),
    Store(usize),
    Neg(Type),
    Not,
    Binary(Op, Type, Type),
    Vector(usize),
    Array(ArrayOp, Scalar, usize),
    RecordNew(u32),
    RecordGet(u32, usize),
    RecordSet(u32, usize),
    Call(String, Vec<Type>, Type),
    Jump(usize),
    BranchFalse(usize),
    BeginCatch(usize, bool),
    EndCatch,
    Print(Type),
    Throw,
    Drop(Type),
    Return(Type),
    Unreachable,
}

pub fn compile(source: &str) -> Result<Module> {
    let program = crate::parser::parse(source)?;
    compile_program(&program)
}

pub fn compile_program(program: &Program) -> Result<Module> {
    let program = crate::monomorphize::expand(program)?;
    crate::checker::check(&program)?;
    let signatures: HashMap<_, _> = program
        .functions
        .iter()
        .map(|f| {
            (
                f.name.clone(),
                (
                    f.params.iter().map(|(_, ty)| *ty).collect::<Vec<_>>(),
                    f.result,
                ),
            )
        })
        .collect();
    let mut functions = Vec::new();
    for function in &program.functions {
        let mut lower = Lower {
            signatures: &signatures,
            records: &program.records,
            scopes: vec![HashMap::new()],
            code: Vec::new(),
            locals: Vec::new(),
            local_names: Vec::new(),
            result: function.result,
        };
        for (name, ty) in &function.params {
            lower.bind(name, *ty);
        }
        lower.block(&function.body, false);
        if function.result == Type::Unit {
            lower.emit(function.span, Kind::Push(Value::Unit));
            lower.emit(function.span, Kind::Return(Type::Unit));
        } else {
            lower.emit(function.span, Kind::Unreachable);
        }
        functions.push(FunctionIr {
            name: function.name.clone(),
            params: function.params.iter().map(|(_, ty)| *ty).collect(),
            result: function.result,
            locals: lower.locals,
            local_names: lower.local_names,
            code: lower.code,
        });
    }
    let module = Module {
        functions,
        records: program.records,
    };
    module.verify()?;
    Ok(module)
}

type Signatures = HashMap<String, (Vec<Type>, Type)>;

struct Lower<'a> {
    signatures: &'a Signatures,
    records: &'a [RecordDef],
    scopes: Vec<HashMap<String, usize>>,
    code: Vec<Instruction>,
    locals: Vec<Type>,
    local_names: Vec<String>,
    result: Type,
}

impl Lower<'_> {
    fn emit(&mut self, span: Span, kind: Kind) -> usize {
        let pc = self.code.len();
        self.code.push(Instruction { span, kind });
        pc
    }

    fn patch(&mut self, pc: usize) {
        let end = self.code.len();
        match &mut self.code[pc].kind {
            Kind::Jump(target) | Kind::BranchFalse(target) | Kind::BeginCatch(target, _) => {
                *target = end
            }
            _ => unreachable!("invalid jump patch"),
        }
    }

    fn bind(&mut self, name: &str, ty: Type) -> usize {
        let slot = self.locals.len();
        self.locals.push(ty);
        self.local_names.push(name.into());
        self.scopes.last_mut().unwrap().insert(name.into(), slot);
        slot
    }

    fn slot(&self, name: &str) -> usize {
        *self
            .scopes
            .iter()
            .rev()
            .find_map(|s| s.get(name))
            .expect("checked name")
    }

    fn block(&mut self, body: &[Stmt], scoped: bool) {
        if scoped {
            self.scopes.push(HashMap::new());
        }
        for stmt in body {
            let span = stmt.span;
            match &stmt.kind {
                StmtKind::Let(name, _, _, expr) => {
                    let ty = self.expr(expr);
                    let slot = self.bind(name, ty);
                    self.emit(span, Kind::Store(slot));
                }
                StmtKind::Assign(name, expr) => {
                    self.expr(expr);
                    self.emit(span, Kind::Store(self.slot(name)));
                }
                StmtKind::Throw(expr) => {
                    self.expr(expr);
                    self.emit(span, Kind::Throw);
                }
                StmtKind::Print(expr) => {
                    let ty = self.expr(expr);
                    self.emit(span, Kind::Print(ty));
                }
                StmtKind::Expr(expr) => {
                    let ty = self.expr(expr);
                    self.emit(span, Kind::Drop(ty));
                }
                StmtKind::Return(expr) => {
                    if let Some(expr) = expr {
                        self.expr(expr);
                    } else {
                        self.emit(span, Kind::Push(Value::Unit));
                    }
                    self.emit(span, Kind::Return(self.result));
                }
                StmtKind::If(cond, yes, no) => {
                    self.expr(cond);
                    let branch = self.emit(span, Kind::BranchFalse(0));
                    self.block(yes, true);
                    let end = self.emit(span, Kind::Jump(0));
                    self.patch(branch);
                    self.block(no, true);
                    self.patch(end);
                }
                StmtKind::While(cond, body) => {
                    let start = self.code.len();
                    self.expr(cond);
                    let branch = self.emit(span, Kind::BranchFalse(0));
                    self.block(body, true);
                    self.emit(span, Kind::Jump(start));
                    self.patch(branch);
                }
            }
        }
        if scoped {
            self.scopes.pop();
        }
    }

    fn expr(&mut self, expr: &Expr) -> Type {
        let span = expr.span;
        let (kind, ty) = match &expr.kind {
            ExprKind::Int(v) => (Kind::Push(Value::Int(*v)), Type::Int),
            ExprKind::Float(v) => (Kind::Push(Value::Float(*v)), Type::Float),
            ExprKind::Bool(v) => (Kind::Push(Value::Bool(*v)), Type::Bool),
            ExprKind::String(v) => (Kind::Push(Value::String(v.as_str().into())), Type::String),
            ExprKind::Name(name) => {
                let slot = self.slot(name);
                (Kind::Load(slot), self.locals[slot])
            }
            ExprKind::Move(name) => {
                let slot = self.slot(name);
                (Kind::Take(slot), self.locals[slot])
            }
            ExprKind::RecordNew(id, args) => {
                for arg in args {
                    self.expr(arg);
                }
                (Kind::RecordNew(*id), Type::Record(*id))
            }
            ExprKind::Member(base, field) | ExprKind::MemberSet(base, field, _) => {
                let Type::Record(id) = self.expr(base) else {
                    unreachable!("checked record")
                };
                let (index, ty) = self.records[id as usize]
                    .field(field)
                    .expect("checked field");
                if let ExprKind::MemberSet(_, _, value) = &expr.kind {
                    self.expr(value);
                    (Kind::RecordSet(id, index), Type::Record(id))
                } else {
                    (Kind::RecordGet(id, index), ty)
                }
            }
            ExprKind::Recover(body, binding, fallback) => {
                let handler = self.emit(span, Kind::BeginCatch(0, binding.is_some()));
                let ty = self.expr(body);
                self.emit(span, Kind::EndCatch);
                let jump = self.emit(span, Kind::Jump(0));
                self.patch(handler);
                if let Some(name) = binding {
                    self.scopes.push(HashMap::new());
                    let slot = self.bind(name, Type::String);
                    self.emit(fallback.span, Kind::Store(slot));
                }
                self.expr(fallback);
                if binding.is_some() {
                    self.scopes.pop();
                }
                self.patch(jump);
                return ty;
            }
            ExprKind::List(items) => {
                for item in items {
                    self.expr(item);
                }
                (Kind::Vector(items.len()), Type::Floats)
            }
            ExprKind::Index(array, index) | ExprKind::IndexSet(array, index, _) => {
                let Type::Array(element) = self.expr(array) else {
                    unreachable!("checked array")
                };
                self.expr(index);
                if let ExprKind::IndexSet(_, _, value) = &expr.kind {
                    self.expr(value);
                    (Kind::Array(ArrayOp::Set, element, 3), Type::Array(element))
                } else {
                    (Kind::Array(ArrayOp::Get, element, 2), element.ty())
                }
            }
            ExprKind::Neg(value) => {
                let ty = self.expr(value);
                (Kind::Neg(ty), ty)
            }
            ExprKind::Not(value) => {
                self.expr(value);
                (Kind::Not, Type::Bool)
            }
            ExprKind::Binary(left, op @ (Op::And | Op::Or), right) => {
                self.expr(left);
                let branch = self.emit(span, Kind::BranchFalse(0));
                if *op == Op::And {
                    self.expr(right);
                } else {
                    self.emit(span, Kind::Push(Value::Bool(true)));
                }
                let end = self.emit(span, Kind::Jump(0));
                self.patch(branch);
                if *op == Op::And {
                    self.emit(span, Kind::Push(Value::Bool(false)));
                } else {
                    self.expr(right);
                }
                self.patch(end);
                return Type::Bool;
            }
            ExprKind::Binary(left, op, right) => {
                let input = self.expr(left);
                self.expr(right);
                let result = if matches!(op, Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge) {
                    Type::Bool
                } else {
                    input
                };
                (Kind::Binary(*op, input, result), result)
            }
            ExprKind::GenericCall(..) => unreachable!("generic call must be expanded"),
            ExprKind::Array(op, element, args) => {
                for arg in args {
                    self.expr(arg);
                }
                let (_, result) = op
                    .signature(*element, args.len())
                    .expect("checked array signature");
                (Kind::Array(*op, *element, args.len()), result)
            }
            ExprKind::Call(name, args) => {
                for arg in args {
                    self.expr(arg);
                }
                let (params, result) = if let Some(signature) = stdlib::signature(name) {
                    signature
                } else {
                    self.signatures[name].clone()
                };
                (Kind::Call(name.clone(), params, result), result)
            }
        };
        self.emit(span, kind);
        ty
    }
}

fn pop(stack: &mut Vec<Type>, expected: Type, span: Span) -> Result<()> {
    if stack.pop() == Some(expected) {
        Ok(())
    } else {
        Err(Diagnostic::new(
            span,
            format!("IR expected stack value {expected}"),
        ))
    }
}

fn valid_binary(op: Op, input: Type, output: Type) -> bool {
    !matches!(op, Op::And | Op::Or) && op.result_type(input) == Some(output)
}

#[derive(Clone, PartialEq, Eq)]
struct State {
    stack: Vec<Type>,
    initialized: Vec<bool>,
    handlers: Vec<(usize, usize, bool)>,
}

impl State {
    fn pop(&mut self, expected: Type, span: Span) -> Result<()> {
        if self
            .handlers
            .last()
            .is_some_and(|(_, base, _)| self.stack.len() <= *base)
        {
            return Err(Diagnostic::new(span, "IR catch operand stack underflow"));
        }
        pop(&mut self.stack, expected, span)
    }
}

impl Module {
    /// Verify signatures, reachable stack shape, branch targets, definite slot
    /// initialization and returns. Every join has an identical operand stack.
    pub fn verify(&self) -> Result<()> {
        let fallback = Span { line: 1, column: 1 };
        let mut signatures = HashMap::new();
        let mut record_names = std::collections::HashSet::new();
        if self.records.len() > 128 {
            return Err(Diagnostic::new(fallback, "IR record count limit exceeded"));
        }
        for record in &self.records {
            let mut fields = std::collections::HashSet::new();
            if record.name.is_empty()
                || !record_names.insert(&record.name)
                || record.fields.is_empty()
                || record.fields.len() > 8
                || record.fields.iter().any(|(name, ty)| {
                    name.is_empty()
                        || !fields.insert(name)
                        || !(ty.scalar().is_some() || matches!(ty, Type::Array(_)))
                })
            {
                return Err(Diagnostic::new(fallback, "invalid IR record definition"));
            }
        }
        for f in &self.functions {
            if signatures
                .insert(f.name.clone(), (f.params.clone(), f.result))
                .is_some()
            {
                return Err(Diagnostic::new(fallback, "duplicate IR function"));
            }
        }
        if signatures.get("main") != Some(&(Vec::new(), Type::Unit)) {
            return Err(Diagnostic::new(fallback, "invalid IR entry point"));
        }
        for function in &self.functions {
            function.verify(&signatures, &self.records)?;
        }
        Ok(())
    }

    pub fn dump(&self) -> String {
        use std::fmt::Write;
        let mut output = String::new();
        for function in &self.functions {
            writeln!(
                output,
                "fn {}({:?}) -> {} locals {:?}",
                function.name, function.params, function.result, function.locals
            )
            .unwrap();
            for (pc, instruction) in function.code.iter().enumerate() {
                writeln!(
                    output,
                    "  {pc:04}  {:?}  @{}:{}",
                    instruction.kind, instruction.span.line, instruction.span.column
                )
                .unwrap();
            }
        }
        output
    }
}

impl FunctionIr {
    fn verify(&self, signatures: &Signatures, records: &[RecordDef]) -> Result<()> {
        let span = self
            .code
            .first()
            .map_or(Span { line: 1, column: 1 }, |i| i.span);
        if self.code.is_empty()
            || self.locals.get(..self.params.len()) != Some(self.params.as_slice())
            || self.locals.contains(&Type::Unit)
            || self.locals.iter().any(|ty| !ty.is_concrete())
            || !self.result.is_concrete()
            || self
                .locals
                .iter()
                .chain(std::iter::once(&self.result))
                .any(|ty| matches!(ty, Type::Record(id) if *id as usize >= records.len()))
        {
            return Err(Diagnostic::new(span, "invalid IR local layout"));
        }
        let mut initialized = vec![false; self.locals.len()];
        initialized[..self.params.len()].fill(true);
        let mut states = vec![None; self.code.len()];
        states[0] = Some(State {
            stack: Vec::new(),
            initialized,
            handlers: Vec::new(),
        });
        let mut work = VecDeque::from([0]);
        while let Some(pc) = work.pop_front() {
            let mut state = states[pc].clone().unwrap();
            let inst = &self.code[pc];
            let span = inst.span;
            let fail = |message| Diagnostic::new(span, message);
            let mut edges = vec![pc + 1];
            let mut exceptional = None;
            match &inst.kind {
                Kind::Push(value) => {
                    let valid = match value {
                        Value::Float(v) => v.is_finite(),
                        Value::Floats(v) => v.len() <= 4096 && v.iter().all(|x| x.is_finite()),
                        Value::String(v) => v.len() <= 1_048_576,
                        Value::Array(_) | Value::Record(_) => false, // aggregate values are constructed by checked instructions
                        _ => true,
                    };
                    if !valid {
                        return Err(fail("invalid IR literal value"));
                    }
                    state.stack.push(value.ty());
                }
                Kind::Load(slot) | Kind::Take(slot) => {
                    let ty = *self
                        .locals
                        .get(*slot)
                        .ok_or_else(|| fail("invalid IR local"))?;
                    if !state.initialized[*slot] {
                        return Err(fail("IR load before initialization"));
                    }
                    state.stack.push(ty);
                    if matches!(inst.kind, Kind::Take(_)) {
                        if !state.handlers.is_empty() {
                            return Err(fail("IR move inside protected expression"));
                        }
                        state.initialized[*slot] = false;
                    }
                }
                Kind::Store(slot) => {
                    let ty = *self
                        .locals
                        .get(*slot)
                        .ok_or_else(|| fail("invalid IR local"))?;
                    state.pop(ty, span)?;
                    state.initialized[*slot] = true;
                }
                Kind::Neg(ty) => {
                    if !ty.supports_negation() {
                        return Err(fail("invalid IR negation"));
                    }
                    state.pop(*ty, span)?;
                    state.stack.push(*ty);
                }
                Kind::Not => {
                    state.pop(Type::Bool, span)?;
                    state.stack.push(Type::Bool);
                }
                Kind::Binary(op, input, result) => {
                    if !valid_binary(*op, *input, *result) {
                        return Err(fail("invalid IR binary operation"));
                    }
                    state.pop(*input, span)?;
                    state.pop(*input, span)?;
                    state.stack.push(*result);
                }
                Kind::Vector(count) => {
                    if *count > 4096 {
                        return Err(fail("IR vector limit exceeded"));
                    }
                    for _ in 0..*count {
                        state.pop(Type::Float, span)?;
                    }
                    state.stack.push(Type::Floats);
                }
                Kind::Array(op, element, count) => {
                    let (params, result) = op
                        .signature(*element, *count)
                        .ok_or_else(|| fail("invalid IR array operation"))?;
                    for ty in params.iter().rev() {
                        state.pop(*ty, span)?;
                    }
                    state.stack.push(result);
                }
                Kind::RecordNew(id) => {
                    let record = records
                        .get(*id as usize)
                        .ok_or_else(|| fail("unknown IR record"))?;
                    for (_, ty) in record.fields.iter().rev() {
                        state.pop(*ty, span)?;
                    }
                    state.stack.push(Type::Record(*id));
                }
                Kind::RecordGet(id, index) | Kind::RecordSet(id, index) => {
                    let (_, ty) = records
                        .get(*id as usize)
                        .and_then(|r| r.fields.get(*index))
                        .ok_or_else(|| fail("unknown IR record field"))?;
                    if matches!(inst.kind, Kind::RecordSet(..)) {
                        state.pop(*ty, span)?;
                        state.pop(Type::Record(*id), span)?;
                        state.stack.push(Type::Record(*id));
                    } else {
                        state.pop(Type::Record(*id), span)?;
                        state.stack.push(*ty);
                    }
                }
                Kind::Call(name, params, result) => {
                    let signature = if let Some(signature) = stdlib::signature(name) {
                        signature
                    } else {
                        signatures
                            .get(name)
                            .cloned()
                            .ok_or_else(|| fail("unknown IR callee"))?
                    };
                    if signature != (params.clone(), *result) {
                        return Err(fail("IR call signature mismatch"));
                    }
                    for ty in params.iter().rev() {
                        state.pop(*ty, span)?;
                    }
                    state.stack.push(*result);
                }
                Kind::Print(ty) | Kind::Drop(ty) => state.pop(*ty, span)?,
                Kind::Throw => {
                    state.pop(Type::String, span)?;
                    edges.clear();
                }
                Kind::Jump(target) => edges = vec![*target],
                Kind::BranchFalse(target) => {
                    state.pop(Type::Bool, span)?;
                    edges.push(*target);
                }
                Kind::BeginCatch(target, binding) => {
                    if state.handlers.len() >= 48 {
                        return Err(fail("IR catch nesting limit exceeded"));
                    }
                    let mut caught = state.clone();
                    if *binding {
                        caught.stack.push(Type::String);
                    }
                    exceptional = Some((*target, caught));
                    state.handlers.push((*target, state.stack.len(), *binding));
                }
                Kind::EndCatch => {
                    let (_, base, _) = state
                        .handlers
                        .pop()
                        .ok_or_else(|| fail("IR catch end without begin"))?;
                    if state.stack.len() != base + 1 {
                        return Err(fail("IR protected expression must leave exactly one value"));
                    }
                }
                Kind::Return(ty) => {
                    if !state.handlers.is_empty() {
                        return Err(fail("IR return inside protected expression"));
                    }
                    if *ty != self.result {
                        return Err(fail("IR return type mismatch"));
                    }
                    state.pop(*ty, span)?;
                    if !state.stack.is_empty() {
                        return Err(fail("IR return leaves stack values"));
                    }
                    edges.clear();
                }
                Kind::Unreachable => return Err(fail("IR reached missing return")),
            }
            for (edge, state) in edges
                .into_iter()
                .map(|edge| (edge, state.clone()))
                .chain(exceptional)
            {
                let next = states
                    .get_mut(edge)
                    .ok_or_else(|| fail("IR target out of bounds"))?;
                if let Some(previous) = next {
                    if previous.stack != state.stack || previous.handlers != state.handlers {
                        return Err(fail(
                            "IR stack or catch state mismatch at control-flow join",
                        ));
                    }
                    let mut changed = false;
                    for (old, new) in previous.initialized.iter_mut().zip(&state.initialized) {
                        if *old && !new {
                            *old = false;
                            changed = true;
                        }
                    }
                    if changed {
                        work.push_back(edge);
                    }
                } else {
                    *next = Some(state.clone());
                    work.push_back(edge);
                }
            }
        }
        Ok(())
    }
}
