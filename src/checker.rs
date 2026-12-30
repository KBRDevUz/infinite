use crate::ast::*;
use crate::stdlib::lookup;
use std::collections::HashMap;

#[derive(Clone, Copy)]
struct Binding {
    ty: Type,
    mutable: bool,
}

type Scope = HashMap<String, Binding>;

pub fn check(program: &Program) -> Result<()> {
    let mut functions = HashMap::new();
    for function in program {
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
    for function in program {
        let mut root = Scope::new();
        for (name, ty) in &function.params {
            if *ty == Type::Unit
                || root
                    .insert(
                        name.clone(),
                        Binding {
                            ty: *ty,
                            mutable: false,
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
            scopes: vec![root],
            result: function.result,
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
    scopes: Vec<Scope>,
    result: Type,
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
                    false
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
                    let yes_returns = self.block(yes, true)?;
                    let no_returns = self.block(no, true)?;
                    yes_returns && no_returns
                }
                StmtKind::While(condition, body) => {
                    require(condition.span, self.expr(condition)?, Type::Bool)?;
                    self.block(body, true)?;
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

    fn expr(&self, expr: &Expr) -> Result<Type> {
        let span = expr.span;
        Ok(match &expr.kind {
            ExprKind::Int(_) => Type::Int,
            ExprKind::Float(_) => Type::Float,
            ExprKind::Bool(_) => Type::Bool,
            ExprKind::String(_) => Type::String,
            ExprKind::Name(name) => self.resolve(name, span)?.ty,
            ExprKind::List(values) => {
                for value in values {
                    require(value.span, self.expr(value)?, Type::Float)?;
                }
                Type::Floats
            }
            ExprKind::Neg(value) => {
                let ty = self.expr(value)?;
                if !matches!(ty, Type::Int | Type::Float) {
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
                let right = self.expr(right)?;
                require(span, right, left)?;
                match op {
                    Op::Eq | Op::Ne if left != Type::Unit => Type::Bool,
                    Op::And | Op::Or if left == Type::Bool => Type::Bool,
                    Op::Lt | Op::Le | Op::Gt | Op::Ge
                        if matches!(left, Type::Int | Type::Float) =>
                    {
                        Type::Bool
                    }
                    Op::Add if left == Type::String => Type::String,
                    Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Rem
                        if matches!(left, Type::Int | Type::Float) =>
                    {
                        left
                    }
                    _ => return Err(Diagnostic::new(span, "unsupported operand types")),
                }
            }
            ExprKind::Call(name, args) => {
                let (parameters, result) = if let Some(signature) = lookup(name) {
                    (signature.params.to_vec(), signature.result)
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
