//! Typed embedding boundary for trusted INFINITE application logic.
//! It is not a network server or an untrusted-code security sandbox.
use crate::{
    ast::{Diagnostic, Result, Span, Type},
    ir, optimizer,
    value::Value,
    vm,
};
use std::collections::HashSet;

const HOST: Span = Span { line: 1, column: 1 };

pub struct Backend {
    module: vm::PreparedModule,
    exports: HashSet<String>,
}

#[derive(Debug)]
pub struct Invocation {
    pub value: Value,
    pub output: String,
}

fn boundary_type(ty: Type) -> bool {
    matches!(
        ty,
        Type::Int | Type::Float | Type::Bool | Type::String | Type::Floats | Type::Unit
    )
}

fn host_size(value: &Value) -> Option<usize> {
    Some(match value {
        Value::Int(_) | Value::Bool(_) => 8,
        Value::Float(v) if v.is_finite() => 8,
        Value::String(s) if s.len() <= 1_048_576 => s.len(),
        Value::Floats(v) if v.len() <= 4096 && v.iter().all(|x| x.is_finite()) => v.len() * 8,
        _ => return None,
    })
}

impl Backend {
    /// Compile and optimize a trusted program once. The host chooses an
    /// explicit allowlist of callable functions, not request-controlled names.
    pub fn compile(source: &str, exports: &[&str]) -> Result<Self> {
        let (module, _) = optimizer::optimize(&ir::compile(source)?)?;
        Self::from_module(module, exports)
    }

    /// Construct from already compiled, independently verified IR.
    pub fn from_module(module: ir::Module, exports: &[&str]) -> Result<Self> {
        let module = vm::PreparedModule::new(module)?;
        let mut allowed = HashSet::new();
        if exports.is_empty() || exports.len() > 128 {
            return Err(Diagnostic::new(HOST, "invalid backend export count"));
        }
        for &name in exports {
            let function = module
                .module()
                .functions
                .iter()
                .find(|f| f.name == name)
                .ok_or_else(|| Diagnostic::new(HOST, "unknown backend export"))?;
            if name == "main"
                || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                || !function
                    .params
                    .iter()
                    .all(|&ty| boundary_type(ty) && ty != Type::Unit)
                || !boundary_type(function.result)
                || !allowed.insert(name.to_owned())
            {
                return Err(Diagnostic::new(
                    HOST,
                    "invalid backend export signature or name",
                ));
            }
        }
        Ok(Self {
            module,
            exports: allowed,
        })
    }

    /// Inspect only explicitly exported signatures.
    pub fn signature(&self, name: &str) -> Option<(&[Type], Type)> {
        if !self.exports.contains(name) {
            return None;
        }
        self.module
            .module()
            .functions
            .iter()
            .find(|f| f.name == name)
            .map(|f| (f.params.as_slice(), f.result))
    }

    /// Each invocation has fresh frames and instruction/output limits.
    /// Arguments are typed and bounded before any program code runs.
    pub fn invoke(&self, name: &str, args: Vec<Value>) -> Result<Invocation> {
        if !self.exports.contains(name) || args.len() > 128 {
            return Err(Diagnostic::new(
                HOST,
                "backend export not allowed or too many arguments",
            ));
        }
        let mut bytes = 0usize;
        for value in &args {
            bytes = bytes.saturating_add(
                host_size(value)
                    .ok_or_else(|| Diagnostic::new(HOST, "invalid backend argument"))?,
            );
            if bytes > 1_048_576 {
                return Err(Diagnostic::new(
                    HOST,
                    "backend argument payload limit exceeded",
                ));
            }
        }
        let (value, output) = self.module.invoke(name, args)?;
        Ok(Invocation { value, output })
    }

    /// Run a bounded batch of independent invocations on scoped OS threads.
    /// Results are returned in input order, including individual diagnostics.
    pub fn invoke_parallel(
        &self,
        name: &str,
        tasks: Vec<Vec<Value>>,
        workers: usize,
    ) -> Result<Vec<Result<Invocation>>> {
        if !self.exports.contains(name) || !(1..=8).contains(&workers) || tasks.len() > 16 {
            return Err(Diagnostic::new(
                HOST,
                "parallel batch requires an allowed export, 1..8 workers and at most 16 tasks",
            ));
        }
        if tasks.is_empty() {
            return Ok(Vec::new());
        }
        let mut total = 0usize;
        for task in &tasks {
            for value in task {
                total = total.saturating_add(
                    host_size(value)
                        .ok_or_else(|| Diagnostic::new(HOST, "invalid parallel argument"))?,
                );
            }
        }
        if total > 4 * 1_048_576 {
            return Err(Diagnostic::new(
                HOST,
                "parallel batch payload limit exceeded",
            ));
        }
        let per_worker = tasks.len().div_ceil(workers);
        std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for chunk in tasks.chunks(per_worker) {
                let handle = std::thread::Builder::new()
                    .spawn_scoped(scope, move || {
                        chunk
                            .iter()
                            .map(|args| self.invoke(name, args.clone()))
                            .collect::<Vec<_>>()
                    })
                    .map_err(|e| Diagnostic::new(HOST, format!("start parallel worker: {e}")))?;
                handles.push(handle);
            }
            let mut results = Vec::new();
            for handle in handles {
                results.extend(
                    handle
                        .join()
                        .map_err(|_| Diagnostic::new(HOST, "parallel worker panicked"))?,
                );
            }
            Ok(results)
        })
    }
}
