//! Independent IR execution engine: explicit call frames and operand stacks.
use crate::{
    ast::{Diagnostic, Result, Span, Type},
    ir::{Kind, Module},
    primitives::{binary, negate},
    stdlib,
    value::Value,
};
use std::{borrow::Cow, collections::HashMap};

const MAX_STEPS: usize = 200_000;
const MAX_FRAMES: usize = 64;
const MAX_OUTPUT: usize = 1_048_576;
const MAX_VECTOR: usize = 4096;

struct Frame {
    function: usize,
    pc: usize,
    locals: Vec<Option<Value>>,
    stack: Vec<Value>,
    handlers: Vec<(usize, usize, bool)>,
}

impl Frame {
    fn new(module: &Module, function: usize, args: Vec<Value>, span: Span) -> Result<Self> {
        let code = &module.functions[function];
        if args.len() != code.params.len()
            || args.iter().zip(&code.params).any(|(v, t)| v.ty() != *t)
        {
            return Err(Diagnostic::new(span, "IR argument mismatch"));
        }
        let mut locals = vec![None; code.locals.len()];
        for (slot, value) in locals.iter_mut().zip(args) {
            *slot = Some(value);
        }
        Ok(Self {
            function,
            pc: 0,
            locals,
            stack: Vec::new(),
            handlers: Vec::new(),
        })
    }

    fn pop(&mut self, span: Span, ty: Type) -> Result<Value> {
        let value = self
            .stack
            .pop()
            .ok_or_else(|| Diagnostic::new(span, "IR stack underflow"))?;
        if value.ty() != ty {
            return Err(Diagnostic::new(span, "IR runtime stack type mismatch"));
        }
        Ok(value)
    }

    fn take_args(&mut self, span: Span, types: &[Type]) -> Result<Vec<Value>> {
        let start = self
            .stack
            .len()
            .checked_sub(types.len())
            .ok_or_else(|| Diagnostic::new(span, "IR stack underflow"))?;
        if self.stack[start..]
            .iter()
            .zip(types)
            .any(|(v, t)| v.ty() != *t)
        {
            return Err(Diagnostic::new(span, "IR runtime argument type mismatch"));
        }
        Ok(self.stack.split_off(start))
    }
}

/// Execute verified IR, independently of the AST traversal interpreter.
/// The VM shares checked primitive operations and standard-library semantics
/// with the reference interpreter. Instruction limits are separate from AST steps.
pub fn execute(module: &Module) -> Result<String> {
    invoke(module, "main", Vec::new()).map(|(_, output)| output)
}

/// Read-only view of the actual unoptimized VM state before an instruction.
pub struct DebugFrame<'a> {
    pub function: &'a str,
    pub span: Span,
    pub names: &'a [String],
    pub locals: &'a [Option<Value>],
}

pub struct DebugView<'a> {
    pub span: Span,
    pub pc: usize,
    pub frames: Vec<DebugFrame<'a>>,
}

pub fn debug(
    module: &Module,
    observer: &mut dyn FnMut(DebugView<'_>) -> Result<()>,
) -> Result<String> {
    invoke_observed(module, "main", Vec::new(), Some(observer)).map(|(_, output)| output)
}

pub(crate) fn invoke(module: &Module, entry: &str, args: Vec<Value>) -> Result<(Value, String)> {
    invoke_observed(module, entry, args, None)
}

type DebugObserver<'a> = &'a mut dyn for<'view> FnMut(DebugView<'view>) -> Result<()>;

fn invoke_observed(
    module: &Module,
    entry: &str,
    args: Vec<Value>,
    observer: Option<DebugObserver<'_>>,
) -> Result<(Value, String)> {
    let machine = Machine::new(module, entry, args)?;
    run_machine(machine, observer)
}

fn run_machine(
    mut machine: Machine<'_>,
    mut observer: Option<DebugObserver<'_>>,
) -> Result<(Value, String)> {
    loop {
        if let Some(callback) = observer.as_mut() {
            machine.observe(callback)?;
        }
        if let Some(done) = machine.step()? {
            return Ok(done);
        }
    }
}

/// An owned immutable, verified IR module and its precomputed dispatch index.
/// Each invocation still receives fresh frames, output and work quotas.
pub(crate) struct PreparedModule {
    module: Module,
    indices: HashMap<String, usize>,
    calls: Vec<Vec<Option<CallTarget>>>,
}

#[derive(Clone, Copy)]
enum CallTarget {
    User(usize),
    Builtin(&'static stdlib::Builtin, bool),
}
fn prepare_calls(
    module: &Module,
    indices: &HashMap<String, usize>,
) -> Vec<Vec<Option<CallTarget>>> {
    module
        .functions
        .iter()
        .map(|f| {
            f.code
                .iter()
                .map(|inst| {
                    if let Kind::Call(name, _, _) = &inst.kind {
                        Some(if let Some((builtin, recovering)) = stdlib::resolve(name) {
                            CallTarget::Builtin(builtin, recovering)
                        } else {
                            CallTarget::User(indices[name])
                        })
                    } else {
                        None
                    }
                })
                .collect()
        })
        .collect()
}

fn index(module: &Module) -> HashMap<String, usize> {
    module
        .functions
        .iter()
        .enumerate()
        .map(|(i, f)| (f.name.clone(), i))
        .collect()
}

impl PreparedModule {
    pub(crate) fn new(module: Module) -> Result<Self> {
        module.verify()?;
        let indices = index(&module);
        let calls = prepare_calls(&module, &indices);
        Ok(Self {
            module,
            indices,
            calls,
        })
    }

    pub(crate) fn module(&self) -> &Module {
        &self.module
    }

    pub(crate) fn invoke(&self, entry: &str, args: Vec<Value>) -> Result<(Value, String)> {
        run_machine(
            Machine::start(
                &self.module,
                Cow::Borrowed(&self.indices),
                Some(&self.calls),
                entry,
                args,
            )?,
            None,
        )
    }
}

/// Shared checked value and call-frame runtime. Native helper blocks drive
/// this one instruction at a time; the VM still owns its own dispatch loop.
pub(crate) struct Machine<'a> {
    module: &'a Module,
    source: Span,
    indices: Cow<'a, HashMap<String, usize>>,
    calls: Option<&'a [Vec<Option<CallTarget>>]>,
    frames: Vec<Frame>,
    remaining: usize,
    work: stdlib::BuiltinBudget,
    output: String,
}

impl<'a> Machine<'a> {
    pub(crate) fn new(module: &'a Module, entry: &str, args: Vec<Value>) -> Result<Self> {
        module.verify()?;
        Self::start(module, Cow::Owned(index(module)), None, entry, args)
    }

    fn start(
        module: &'a Module,
        indices: Cow<'a, HashMap<String, usize>>,
        calls: Option<&'a [Vec<Option<CallTarget>>]>,
        entry: &str,
        args: Vec<Value>,
    ) -> Result<Self> {
        let source = Span { line: 1, column: 1 };
        let entry = *indices
            .get(entry)
            .ok_or_else(|| Diagnostic::new(source, "missing entry function"))?;
        Ok(Self {
            module,
            source,
            indices,
            calls,
            frames: vec![Frame::new(module, entry, args, source)?],
            remaining: MAX_STEPS,
            work: stdlib::BuiltinBudget::new(),
            output: String::new(),
        })
    }

    pub(crate) fn position(&self) -> Option<(usize, usize)> {
        self.frames.last().map(|f| (f.function, f.pc))
    }

    fn observe(
        &self,
        callback: &mut dyn for<'view> FnMut(DebugView<'view>) -> Result<()>,
    ) -> Result<()> {
        let active = self.frames.last().expect("active frame");
        let current = &self.module.functions[active.function];
        let span = current
            .code
            .get(active.pc)
            .ok_or_else(|| Diagnostic::new(self.source, "IR program counter out of bounds"))?
            .span;
        let views = self
            .frames
            .iter()
            .enumerate()
            .rev()
            .map(|(index, frame)| {
                let function = &self.module.functions[frame.function];
                let pc = if index + 1 == self.frames.len() {
                    frame.pc
                } else {
                    frame.pc.saturating_sub(1)
                };
                DebugFrame {
                    function: &function.name,
                    span: function.code.get(pc).map_or(self.source, |inst| inst.span),
                    names: &function.local_names,
                    locals: &frame.locals,
                }
            })
            .collect();
        callback(DebugView {
            span,
            pc: active.pc,
            frames: views,
        })?;

        Ok(())
    }

    pub(crate) fn step(&mut self) -> Result<Option<(Value, String)>> {
        let Self {
            module,
            source,
            indices,
            calls,
            frames,
            remaining,
            work,
            output,
        } = self;
        let source = *source;
        macro_rules! recover {
            ($result:expr) => {
                match $result {
                    Ok(value) => value,
                    Err(error) => {
                        if error.recoverable {
                            if let Some(index) =
                                frames.iter().rposition(|frame| !frame.handlers.is_empty())
                            {
                                frames.truncate(index + 1);
                                let frame = &mut frames[index];
                                let (target, base, binding) =
                                    frame.handlers.pop().expect("active catch");
                                frame.stack.truncate(base);
                                if binding {
                                    frame.stack.push(Value::String(error.message.into()));
                                }
                                frame.pc = target;
                                return Ok(None);
                            }
                        }
                        return Err(error);
                    }
                }
            };
        }
        let frame = frames.last_mut().expect("active frame");
        let function = &module.functions[frame.function];
        let instruction = function
            .code
            .get(frame.pc)
            .ok_or_else(|| Diagnostic::new(source, "IR program counter out of bounds"))?;
        let span = instruction.span;
        *remaining = remaining
            .checked_sub(1)
            .ok_or_else(|| Diagnostic::new(span, "execution step limit exceeded"))?;
        frame.pc += 1;
        match &instruction.kind {
            Kind::Push(value) => frame.stack.push(value.clone()),
            Kind::Load(slot) => {
                let value = frame
                    .locals
                    .get(*slot)
                    .and_then(Option::as_ref)
                    .ok_or_else(|| Diagnostic::new(span, "IR load before initialization"))?;
                frame.stack.push(value.clone());
            }
            Kind::Take(slot) => {
                let value = frame
                    .locals
                    .get_mut(*slot)
                    .and_then(Option::take)
                    .ok_or_else(|| Diagnostic::new(span, "IR take before initialization"))?;
                frame.stack.push(value);
            }
            Kind::Store(slot) => {
                let value = frame.pop(span, function.locals[*slot])?;
                frame.locals[*slot] = Some(value);
            }
            Kind::Neg(ty) => {
                let value = frame.pop(span, *ty)?;
                let value = recover!(negate(span, value));
                frame.stack.push(value);
            }
            Kind::Not => {
                let value = frame.pop(span, Type::Bool)?;
                frame.stack.push(Value::Bool(value == Value::Bool(false)));
            }
            Kind::Binary(op, input, result) => {
                let right = frame.pop(span, *input)?;
                let left = frame.pop(span, *input)?;
                let value = recover!(binary(span, *op, left, right));
                if value.ty() != *result {
                    return Err(Diagnostic::new(span, "IR binary result mismatch"));
                }
                frame.stack.push(value);
            }
            Kind::Vector(count) => {
                if *count > MAX_VECTOR {
                    return Err(Diagnostic::new(span, "list limit exceeded"));
                }
                let values = frame.take_args(span, &vec![Type::Float; *count])?;
                let list: Vec<f64> = values
                    .into_iter()
                    .map(|v| match v {
                        Value::Float(n) => n,
                        _ => unreachable!("validated vector element"),
                    })
                    .collect();
                frame.stack.push(Value::Floats(list.into()));
            }
            Kind::Array(op, element, count) => {
                let (params, result) = op
                    .signature(*element, *count)
                    .ok_or_else(|| Diagnostic::new(span, "invalid IR array operation"))?;
                let args = frame.take_args(span, &params)?;
                let value = recover!(crate::collections::call(*op, *element, args, span));
                if value.ty() != result {
                    return Err(Diagnostic::new(span, "IR array result mismatch"));
                }
                frame.stack.push(value);
            }
            Kind::RecordNew(id) => {
                let record = &module.records[*id as usize];
                let types = record.types();
                let args = frame.take_args(span, &types)?;
                frame.stack.push(crate::value::RecordValue::create(
                    *id,
                    &record.name,
                    &types,
                    args,
                    span,
                )?);
            }
            Kind::RecordGet(id, index) => {
                let ty = module.records[*id as usize].fields[*index].1;
                let base = frame.pop(span, Type::Record(*id))?;
                frame
                    .stack
                    .push(crate::value::RecordValue::get(base, *id, *index, ty, span)?);
            }
            Kind::RecordSet(id, index) => {
                let ty = module.records[*id as usize].fields[*index].1;
                let value = frame.pop(span, ty)?;
                let base = frame.pop(span, Type::Record(*id))?;
                frame.stack.push(crate::value::RecordValue::set(
                    base, *id, *index, value, span,
                )?);
            }
            Kind::Call(name, params, result) => {
                let args = frame.take_args(span, params)?;
                let target = calls
                    .and_then(|table| table[frame.function][frame.pc - 1])
                    .or_else(|| {
                        stdlib::resolve(name)
                            .map(|(builtin, recovering)| CallTarget::Builtin(builtin, recovering))
                            .or_else(|| indices.get(name.as_str()).copied().map(CallTarget::User))
                    })
                    .ok_or_else(|| Diagnostic::new(span, "unknown IR function"))?;
                if let CallTarget::Builtin(builtin, recovering) = target {
                    let value = recover!(stdlib::invoke(builtin, recovering, args, work, span));
                    if value.ty() != *result {
                        return Err(Diagnostic::new(span, "IR built-in result mismatch"));
                    }
                    frame.stack.push(value);
                } else {
                    if frames.len() >= MAX_FRAMES {
                        return Err(Diagnostic::new(span, "call depth limit exceeded"));
                    }
                    let CallTarget::User(target) = target else {
                        unreachable!("resolved call")
                    };
                    frames.push(Frame::new(module, target, args, span)?);
                }
            }
            Kind::BeginCatch(target, binding) => {
                frame.handlers.push((*target, frame.stack.len(), *binding))
            }
            Kind::EndCatch => {
                frame.handlers.pop().expect("verified catch");
            }
            Kind::Jump(target) => frame.pc = *target,
            Kind::BranchFalse(target) => {
                if frame.pop(span, Type::Bool)? == Value::Bool(false) {
                    frame.pc = *target;
                }
            }
            Kind::Throw => {
                let Value::String(message) = frame.pop(span, Type::String)? else {
                    unreachable!("checked throw")
                };
                recover!(Err::<(), Diagnostic>(Diagnostic::domain(
                    span,
                    message.to_string()
                )));
                unreachable!("throw always fails");
            }
            Kind::Print(ty) => {
                let value = frame.pop(span, *ty)?;
                let limit = MAX_OUTPUT
                    .checked_sub(output.len() + 1)
                    .ok_or_else(|| Diagnostic::new(span, "output limit exceeded"))?;
                let text = value.render(limit).map_err(|e| Diagnostic::new(span, e))?;
                output.push_str(&text);
                output.push('\n');
            }
            Kind::Drop(ty) => {
                frame.pop(span, *ty)?;
            }
            Kind::Return(ty) => {
                let value = frame.pop(span, *ty)?;
                if !frame.stack.is_empty() || value.ty() != function.result {
                    return Err(Diagnostic::new(span, "invalid IR return"));
                }
                frames.pop();
                if let Some(caller) = frames.last_mut() {
                    caller.stack.push(value);
                } else {
                    return Ok(Some((value, std::mem::take(output))));
                }
            }
            Kind::Unreachable => {
                return Err(Diagnostic::new(span, "reached unreachable IR instruction"))
            }
        }
        Ok(None)
    }
}
