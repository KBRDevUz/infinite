use crate::ast::*;
use crate::stdlib::signature;
use std::collections::HashMap;

#[derive(Clone, Copy)]
struct Binding {
    ty: Type,
    mutable: bool,
    available: bool,
}

type Scope = HashMap<String, Binding>;

pub fn check(program: &Program) -> Result<()> {
    let mut functions = HashMap::new();
    for function in &program.functions {
        if !function.type_params.is_empty()
            || !function.result.is_concrete()
            || function.params.iter().any(|(_, ty)| !ty.is_concrete())
        {
            return Err(Diagnostic::new(
                function.span,
                "unexpanded generic function",
            ));
        }
        if functions.insert(function.name.as_str(), function).is_some() {
            return Err(Diagnostic::new(
                function.span,
                format!("duplicate function '{}'", function.name),
            ));
        }
    }
    let fallback = Span { line: 1, column: 1 };
    let main = functions
        .get("main")
        .ok_or_else(|| Diagnostic::new(fallback, "missing main function"))?;
    if !main.params.is_empty() || main.result != Type::Unit {
        return Err(Diagnostic::new(
            main.span,
            "main must have no parameters and return unit",
        ));
    }
    for function in &program.functions {
        let mut root = Scope::new();
        for (name, ty) in &function.params {
            if *ty == Type::Unit
                || root
                    .insert(
                        name.clone(),
                        Binding {
                            ty: *ty,
                            mutable: false,
                            available: true,
                        },
                    )
                    .is_some()
            {
                return Err(Diagnostic::new(
                    function.span,
                    format!("invalid or duplicate parameter '{name}'"),
                ));
            }
        }
        let mut checker = Checker {
            functions: &functions,
            records: &program.records,
            scopes: vec![root],
            result: function.result,
            protected: false,
        };
        let returns = checker.block(&function.body, false)?;
        if function.result != Type::Unit && !returns {
            return Err(Diagnostic::new(
                function.span,
                "not all paths return a value",
            ));
        }
    }
    Ok(())
}

struct Checker<'a> {
    functions: &'a HashMap<&'a str, &'a Function>,
    records: &'a [RecordDef],
    scopes: Vec<Scope>,
    result: Type,
    protected: bool,
}

fn require(span: Span, actual: Type, expected: Type) -> Result<()> {
    if actual == expected {
        Ok(())
    } else {
        Err(Diagnostic::new(
            span,
            format!("expected {expected}, got {actual}"),
        ))
    }
}

impl Checker<'_> {
    fn resolve(&self, name: &str, span: Span) -> Result<Binding> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).copied())
            .ok_or_else(|| Diagnostic::new(span, format!("undefined variable '{name}'")))
    }

    fn slot_mut(&mut self, name: &str) -> &mut Binding {
        self.scopes
            .iter_mut()
            .rev()
            .find_map(|scope| scope.get_mut(name))
            .expect("resolved binding")
    }

    fn available(&self, name: &str, span: Span) -> Result<Binding> {
        let binding = self.resolve(name, span)?;
        if !binding.available {
            return Err(Diagnostic::new(
                span,
                format!("use after move: '{name}' is not available"),
            ));
        }
        Ok(binding)
    }

    fn merge(&mut self, other: &[Scope]) {
        for (current, alternative) in self.scopes.iter_mut().zip(other) {
            for (name, binding) in current {
                binding.available &= alternative[name].available;
            }
        }
    }

    fn block(&mut self, body: &[Stmt], scoped: bool) -> Result<bool> {
        if scoped {
            self.scopes.push(Scope::new());
        }
        let mut returned = false;
        for stmt in body {
            let span = stmt.span;
            let does_return = match &stmt.kind {
                StmtKind::Let(name, mutable, annotation, expr) => {
                    let ty = self.expr(expr)?;
                    if let Some(annotation) = annotation {
                        require(span, ty, *annotation)?;
                    }
                    if ty == Type::Unit {
                        return Err(Diagnostic::new(span, "unit cannot be stored"));
                    }
                    let scope = self.scopes.last_mut().unwrap();
                    if scope.contains_key(name) {
                        return Err(Diagnostic::new(
                            span,
                            format!("duplicate variable '{name}'"),
                        ));
                    }
                    scope.insert(
                        name.clone(),
                        Binding {
                            ty,
                            mutable: *mutable,
                            available: true,
                        },
                    );
                    false
                }
                StmtKind::Assign(name, expr) => {
                    let binding = self.resolve(name, span)?;
                    if !binding.mutable {
                        return Err(Diagnostic::new(span, "cannot assign to immutable binding"));
                    }
                    require(span, self.expr(expr)?, binding.ty)?;
                    self.slot_mut(name).available = true;
                    false
                }
                StmtKind::Throw(expr) => {
                    require(expr.span, self.expr(expr)?, Type::String)?;
                    true
                }
                StmtKind::Print(expr) | StmtKind::Expr(expr) => {
                    self.expr(expr)?;
                    false
                }
                StmtKind::Return(expr) => {
                    let ty = match expr {
                        Some(expr) => self.expr(expr)?,
                        None => Type::Unit,
                    };
                    require(span, ty, self.result)?;
                    true
                }
                StmtKind::If(condition, yes, no) => {
                    require(condition.span, self.expr(condition)?, Type::Bool)?;
                    let entry = self.scopes.clone();
                    let yes_returns = self.block(yes, true)?;
                    let yes_state = self.scopes.clone();
                    self.scopes = entry;
                    let no_returns = self.block(no, true)?;
                    if no_returns && !yes_returns {
                        self.scopes = yes_state;
                    } else if !yes_returns && !no_returns {
                        self.merge(&yes_state);
                    }
                    yes_returns && no_returns
                }
                StmtKind::While(condition, body) => {
                    let header = self.scopes.clone();
                    require(condition.span, self.expr(condition)?, Type::Bool)?;
                    let exit = self.scopes.clone();
                    let body_returns = self.block(body, true)?;
                    if !body_returns {
                        for (before, after) in header.iter().zip(&self.scopes) {
                            for (name, binding) in before {
                                if binding.available && !after[name].available {
                                    return Err(Diagnostic::new(
                                        span,
                                        format!(
                                            "move of '{name}' is not restored before loop backedge"
                                        ),
                                    ));
                                }
                            }
                        }
                    }
                    self.scopes = exit;
                    false
                }
            };
            returned |= does_return;
        }
        if scoped {
            self.scopes.pop();
        }
        Ok(returned)
    }

    fn expr(&mut self, expr: &Expr) -> Result<Type> {
        let span = expr.span;
        Ok(match &expr.kind {
            ExprKind::Int(_) => Type::Int,
            ExprKind::Float(_) => Type::Float,
            ExprKind::Bool(_) => Type::Bool,
            ExprKind::String(_) => Type::String,
            ExprKind::Name(name) => self.available(name, span)?.ty,
            ExprKind::Move(name) => {
                if self.protected {
                    return Err(Diagnostic::new(
                        span,
                        "move is not allowed inside a protected expression",
                    ));
                }
                let binding = self.available(name, span)?;
                self.slot_mut(name).available = false;
                binding.ty
            }
            ExprKind::RecordNew(id, args) => {
                let record = self
                    .records
                    .get(*id as usize)
                    .ok_or_else(|| Diagnostic::new(span, "unknown record"))?;
                let params = record.types();
                if args.len() != params.len() {
                    return Err(Diagnostic::new(
                        span,
                        "record constructor argument count mismatch",
                    ));
                }
                for (arg, ty) in args.iter().zip(params) {
                    require(arg.span, self.expr(arg)?, ty)?;
                }
                Type::Record(*id)
            }
            ExprKind::Member(base, field) | ExprKind::MemberSet(base, field, _) => {
                let Type::Record(id) = self.expr(base)? else {
                    return Err(Diagnostic::new(span, "member access requires a record"));
                };
                let (_, ty) = self
                    .records
                    .get(id as usize)
                    .and_then(|r| r.field(field))
                    .ok_or_else(|| Diagnostic::new(span, format!("unknown field '{field}'")))?;
                if let ExprKind::MemberSet(_, _, value) = &expr.kind {
                    require(value.span, self.expr(value)?, ty)?;
                    Type::Record(id)
                } else {
                    ty
                }
            }
            ExprKind::Recover(body, binding, fallback) => {
                let outer = self.protected;
                self.protected = true;
                let result = self.expr(body)?;
                self.protected = outer;
                let success = self.scopes.clone();
                if let Some(name) = binding {
                    self.scopes.push(HashMap::from([(
                        name.clone(),
                        Binding {
                            ty: Type::String,
                            mutable: false,
                            available: true,
                        },
                    )]));
                }
                let alternative = self.expr(fallback)?;
                if binding.is_some() {
                    self.scopes.pop();
                }
                require(fallback.span, alternative, result)?;
                self.merge(&success);
                result
            }
            ExprKind::List(values) => {
                for value in values {
                    require(value.span, self.expr(value)?, Type::Float)?;
                }
                Type::Floats
            }
            ExprKind::Index(array, index) | ExprKind::IndexSet(array, index, _) => {
                let Type::Array(element) = self.expr(array)? else {
                    return Err(Diagnostic::new(span, "indexing requires array<T>"));
                };
                require(index.span, self.expr(index)?, Type::Int)?;
                if let ExprKind::IndexSet(_, _, value) = &expr.kind {
                    require(value.span, self.expr(value)?, element.ty())?;
                    Type::Array(element)
                } else {
                    element.ty()
                }
            }
            ExprKind::Neg(value) => {
                let ty = self.expr(value)?;
                if !ty.supports_negation() {
                    return Err(Diagnostic::new(span, "negation requires number"));
                }
                ty
            }
            ExprKind::Not(value) => {
                require(span, self.expr(value)?, Type::Bool)?;
                Type::Bool
            }
            ExprKind::Binary(left, op, right) => {
                let left = self.expr(left)?;
                let skipped = if matches!(op, Op::And | Op::Or) {
                    Some(self.scopes.clone())
                } else {
                    None
                };
                let right = self.expr(right)?;
                if let Some(skipped) = skipped {
                    self.merge(&skipped);
                }
                require(span, right, left)?;
                op.result_type(left)
                    .ok_or_else(|| Diagnostic::new(span, "unsupported operand types"))?
            }
            ExprKind::GenericCall(..) => {
                return Err(Diagnostic::new(span, "unexpanded generic call"))
            }
            ExprKind::Array(op, element, args) => {
                let (parameters, result) = op.signature(*element, args.len()).ok_or_else(|| {
                    Diagnostic::new(
                        span,
                        format!("{}: invalid arguments or size limit", op.name()),
                    )
                })?;
                for (arg, expected) in args.iter().zip(parameters) {
                    require(arg.span, self.expr(arg)?, expected)?;
                }
                result
            }
            ExprKind::Call(name, args) => {
                let (parameters, result) = if let Some(signature) = signature(name) {
                    signature
                } else if let Some(function) = self.functions.get(name.as_str()) {
                    (
                        function.params.iter().map(|(_, ty)| *ty).collect(),
                        function.result,
                    )
                } else {
                    return Err(Diagnostic::new(span, format!("unknown function '{name}'")));
                };
                if args.len() != parameters.len() {
                    return Err(Diagnostic::new(
                        span,
                        format!(
                            "{name} expects {} arguments, got {}",
                            parameters.len(),
                            args.len()
                        ),
                    ));
                }
                for (arg, expected) in args.iter().zip(parameters) {
                    require(arg.span, self.expr(arg)?, expected)?;
                }
                result
            }
        })
    }
}
