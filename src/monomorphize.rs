//! Bounded explicit generic specialization before ordinary static checking.
//! No runtime type dispatch or inference. Uninstantiated bodies remain templates.
use crate::{ast::*, stdlib};
use std::collections::{HashMap, HashSet, VecDeque};

const MAX_SPECIALIZATIONS: usize = 128;
const MAX_FUNCTIONS: usize = 512;
const MAX_GENERATED_NODES: usize = 100_000;

struct Request<'a> {
    function: &'a Function,
    name: String,
    types: Vec<Type>,
}
struct Expansion<'a> {
    definitions: HashMap<&'a str, &'a Function>,
    cache: HashMap<(String, Vec<Type>), String>,
    pending: VecDeque<Request<'a>>,
    generated_nodes: usize,
}
fn substitute(ty: Type, types: &[Type], span: Span) -> Result<Type> {
    match ty {
        Type::Parameter(i) => types
            .get(i as usize)
            .copied()
            .ok_or_else(|| Diagnostic::new(span, "unknown type parameter")),
        Type::ArrayParameter(i) => {
            let value = types
                .get(i as usize)
                .copied()
                .ok_or_else(|| Diagnostic::new(span, "unknown type parameter"))?;
            Ok(Type::Array(value.scalar().ok_or_else(|| {
                Diagnostic::new(span, "array element must be a non-array, non-unit type")
            })?))
        }
        _ => Ok(ty),
    }
}
pub fn expand(program: &Program) -> Result<Program> {
    let span = Span { line: 1, column: 1 };
    if program.functions.len() > MAX_FUNCTIONS {
        return Err(Diagnostic::new(span, "function limit exceeded"));
    }
    let mut ctx = Expansion {
        definitions: HashMap::new(),
        cache: HashMap::new(),
        pending: VecDeque::new(),
        generated_nodes: 0,
    };
    for function in &program.functions {
        if ctx.definitions.insert(&function.name, function).is_some() {
            return Err(Diagnostic::new(
                function.span,
                format!("duplicate function '{}'", function.name),
            ));
        }
        if function.name == "main" && !function.type_params.is_empty() {
            return Err(Diagnostic::new(function.span, "main cannot be generic"));
        }
        let mut names = HashSet::new();
        if function.type_params.len() > 4
            || function.type_params.iter().any(|name| !names.insert(name))
        {
            return Err(Diagnostic::new(
                function.span,
                "invalid or duplicate type parameter",
            ));
        }
        names.clear();
        for (name, ty) in &function.params {
            if *ty == Type::Unit || !names.insert(name) {
                return Err(Diagnostic::new(
                    function.span,
                    format!("invalid or duplicate parameter '{name}'"),
                ));
            }
        }
        if function.type_params.is_empty() {
            ctx.pending.push_back(Request {
                function,
                name: function.name.clone(),
                types: Vec::new(),
            });
        }
    }
    let base_count = ctx.pending.len();
    let mut result = Vec::new();
    while let Some(request) = ctx.pending.pop_front() {
        let mut f = request.function.clone();
        f.name = request.name;
        f.type_params.clear();
        for (_, ty) in &mut f.params {
            *ty = substitute(*ty, &request.types, f.span)?;
        }
        f.result = substitute(f.result, &request.types, f.span)?;
        ctx.block(&mut f.body, &request.types)?;
        result.push(f);
        if base_count + ctx.cache.len() > MAX_FUNCTIONS {
            return Err(Diagnostic::new(span, "expanded function limit exceeded"));
        }
    }
    Ok(Program {
        functions: result,
        records: program.records.clone(),
    })
}
impl Expansion<'_> {
    fn spend(&mut self, types: &[Type], span: Span) -> Result<()> {
        if !types.is_empty() {
            self.generated_nodes += 1;
            if self.generated_nodes > MAX_GENERATED_NODES {
                return Err(Diagnostic::new(
                    span,
                    "generic generated-node limit exceeded",
                ));
            }
        }
        Ok(())
    }
    fn request(&mut self, name: &str, types: Vec<Type>, span: Span) -> Result<String> {
        if stdlib::resolve(name).is_some() {
            return Err(Diagnostic::new(span, format!("{name} is not generic")));
        }
        let function = *self
            .definitions
            .get(name)
            .ok_or_else(|| Diagnostic::new(span, format!("unknown function '{name}'")))?;
        if function.type_params.is_empty() {
            return Err(Diagnostic::new(span, format!("{name} is not generic")));
        }
        if function.type_params.len() != types.len() {
            return Err(Diagnostic::new(
                span,
                format!(
                    "{name} expects {} type arguments, got {}",
                    function.type_params.len(),
                    types.len()
                ),
            ));
        }
        if types
            .iter()
            .any(|ty| *ty == Type::Unit || !ty.is_concrete())
        {
            return Err(Diagnostic::new(
                span,
                "generic type arguments must be concrete non-unit types",
            ));
        }
        let key = (name.to_owned(), types.clone());
        if let Some(found) = self.cache.get(&key) {
            return Ok(found.clone());
        }
        if self.cache.len() >= MAX_SPECIALIZATIONS {
            return Err(Diagnostic::new(
                span,
                "generic specialization limit exceeded",
            ));
        }
        // A dollar sign is not a source identifier character. The monotonically
        // assigned suffix avoids collisions and keeps expansion deterministic.
        let resolved = format!("{name}$g{}", self.cache.len());
        self.cache.insert(key, resolved.clone());
        self.pending.push_back(Request {
            function,
            name: resolved.clone(),
            types,
        });
        Ok(resolved)
    }
    fn block(&mut self, body: &mut [Stmt], types: &[Type]) -> Result<()> {
        for stmt in body {
            self.spend(types, stmt.span)?;
            match &mut stmt.kind {
                StmtKind::Let(_, _, annotation, x) => {
                    if let Some(ty) = annotation {
                        *ty = substitute(*ty, types, stmt.span)?;
                    }
                    self.expr(x, types)?;
                }
                StmtKind::Assign(_, x)
                | StmtKind::Print(x)
                | StmtKind::Throw(x)
                | StmtKind::Expr(x)
                | StmtKind::Return(Some(x)) => self.expr(x, types)?,
                StmtKind::Return(None) => {}
                StmtKind::If(x, a, b) => {
                    self.expr(x, types)?;
                    self.block(a, types)?;
                    self.block(b, types)?;
                }
                StmtKind::While(x, b) => {
                    self.expr(x, types)?;
                    self.block(b, types)?;
                }
            }
        }
        Ok(())
    }
    fn expr(&mut self, expr: &mut Expr, types: &[Type]) -> Result<()> {
        let span = expr.span;
        self.spend(types, span)?;
        match &mut expr.kind {
            ExprKind::GenericCall(name, arguments, values) => {
                for x in values.iter_mut() {
                    self.expr(x, types)?;
                }
                let args = arguments
                    .iter()
                    .map(|ty| substitute(*ty, types, span))
                    .collect::<Result<Vec<_>>>()?;
                if let Some(op) = ArrayOp::lookup(name) {
                    if args.len() != 1 {
                        return Err(Diagnostic::new(
                            span,
                            "array intrinsic expects one type argument",
                        ));
                    }
                    let element = args[0].scalar().ok_or_else(|| {
                        Diagnostic::new(span, "array element must be a non-array, non-unit type")
                    })?;
                    expr.kind = ExprKind::Array(op, element, std::mem::take(values));
                } else {
                    let resolved = self.request(name, args, span)?;
                    expr.kind = ExprKind::Call(resolved, std::mem::take(values));
                }
            }
            ExprKind::Call(name, values) => {
                if ArrayOp::lookup(name).is_some()
                    || self
                        .definitions
                        .get(name.as_str())
                        .is_some_and(|f| !f.type_params.is_empty())
                {
                    return Err(Diagnostic::new(
                        span,
                        format!("{name} requires explicit type arguments"),
                    ));
                }
                for x in values {
                    self.expr(x, types)?;
                }
            }
            ExprKind::Array(_, _, values)
            | ExprKind::List(values)
            | ExprKind::RecordNew(_, values) => {
                for x in values {
                    self.expr(x, types)?;
                }
            }
            ExprKind::Neg(x) | ExprKind::Not(x) | ExprKind::Member(x, _) => self.expr(x, types)?,
            ExprKind::IndexSet(a, b, c) => {
                self.expr(a, types)?;
                self.expr(b, types)?;
                self.expr(c, types)?;
            }
            ExprKind::Binary(a, _, b)
            | ExprKind::Index(a, b)
            | ExprKind::Recover(a, _, b)
            | ExprKind::MemberSet(a, _, b) => {
                self.expr(a, types)?;
                self.expr(b, types)?;
            }
            _ => {}
        }
        Ok(())
    }
}
