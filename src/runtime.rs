use crate::{ast::*, stdlib, value::Value};
use std::collections::HashMap;

const LIMIT: usize = 200_000;
const MAX_OUTPUT: usize = 1_048_576;
type Scope = HashMap<String, Value>;

pub fn execute(program: &Program) -> Result<String> {
    let functions = program.iter().map(|f| (f.name.as_str(), f)).collect();
    let mut vm = Runtime {
        functions,
        remaining: LIMIT,
        depth: 0,
        output: String::new(),
    };
    vm.call(Span { line: 1, column: 1 }, "main", Vec::new())?;
    Ok(vm.output)
}

struct Runtime<'a> {
    functions: HashMap<&'a str, &'a Function>,
    remaining: usize,
    depth: usize,
    output: String,
}

impl Runtime<'_> {
    fn step(&mut self, span: Span) -> Result<()> {
        self.remaining = self
            .remaining
            .checked_sub(1)
            .ok_or_else(|| Diagnostic::new(span, "execution step limit exceeded"))?;
        Ok(())
    }

    fn call(&mut self, span: Span, name: &str, args: Vec<Value>) -> Result<Value> {
        self.step(span)?;
        if let Some(builtin) = stdlib::lookup(name) {
            return (builtin.run)(&args).map_err(|e| Diagnostic::new(span, format!("{name}: {e}")));
        }
        if self.depth >= 64 {
            return Err(Diagnostic::new(span, "call depth limit exceeded"));
        }
        let function = *self
            .functions
            .get(name)
            .ok_or_else(|| Diagnostic::new(span, "unknown function"))?;
        let root = function
            .params
            .iter()
            .map(|(name, _)| name.clone())
            .zip(args)
            .collect();
        self.depth += 1;
        let returned = self.block(&function.body, &mut vec![root], false);
        self.depth -= 1;
        Ok(returned?.unwrap_or(Value::Unit))
    }

    fn block(
        &mut self,
        body: &[Stmt],
        scopes: &mut Vec<Scope>,
        scoped: bool,
    ) -> Result<Option<Value>> {
        if scoped {
            scopes.push(Scope::new());
        }
        let mut returned = None;
        for stmt in body {
            let span = stmt.span;
            self.step(span)?;
            match &stmt.kind {
                StmtKind::Let(name, _, _, expr) => {
                    let value = self.expr(expr, scopes)?;
                    scopes.last_mut().unwrap().insert(name.clone(), value);
                }
                StmtKind::Assign(name, expr) => {
                    let value = self.expr(expr, scopes)?;
                    let slot = scopes
                        .iter_mut()
                        .rev()
                        .find_map(|scope| scope.get_mut(name))
                        .ok_or_else(|| Diagnostic::new(span, "undefined variable"))?;
                    *slot = value;
                }
                StmtKind::Print(expr) => {
                    let text = self.expr(expr, scopes)?.to_string();
                    if self.output.len() + text.len() + 1 > MAX_OUTPUT {
                        return Err(Diagnostic::new(span, "output limit exceeded"));
                    }
                    self.output.push_str(&text);
                    self.output.push('\n');
                }
                StmtKind::Expr(expr) => {
                    self.expr(expr, scopes)?;
                }
                StmtKind::Return(expr) => {
                    returned = Some(match expr {
                        Some(value) => self.expr(value, scopes)?,
                        None => Value::Unit,
                    });
                    break;
                }
                StmtKind::If(condition, yes, no) => {
                    let body = if self.expr(condition, scopes)? == Value::Bool(true) {
                        yes
                    } else {
                        no
                    };
                    returned = self.block(body, scopes, true)?;
                    if returned.is_some() {
                        break;
                    }
                }
                StmtKind::While(condition, body) => {
                    while self.expr(condition, scopes)? == Value::Bool(true) {
                        self.step(span)?;
                        returned = self.block(body, scopes, true)?;
                        if returned.is_some() {
                            break;
                        }
                    }
                    if returned.is_some() {
                        break;
                    }
                }
            }
        }
        if scoped {
            scopes.pop();
        }
        Ok(returned)
    }

    fn expr(&mut self, expr: &Expr, scopes: &[Scope]) -> Result<Value> {
        let span = expr.span;
        self.step(span)?;
        match &expr.kind {
            ExprKind::Int(v) => Ok(Value::Int(*v)),
            ExprKind::Float(v) => Ok(Value::Float(*v)),
            ExprKind::Bool(v) => Ok(Value::Bool(*v)),
            ExprKind::String(v) => Ok(Value::String(v.as_str().into())),
            ExprKind::Name(name) => scopes
                .iter()
                .rev()
                .find_map(|s| s.get(name).cloned())
                .ok_or_else(|| Diagnostic::new(span, "undefined variable")),
            ExprKind::List(values) => {
                if values.len() > 4096 {
                    return Err(Diagnostic::new(span, "list limit exceeded"));
                }
                let mut list = Vec::new();
                for value in values {
                    if let Value::Float(v) = self.expr(value, scopes)? {
                        list.push(v);
                    } else {
                        return Err(Diagnostic::new(span, "expected float"));
                    }
                }
                Ok(Value::Floats(list.into()))
            }
            ExprKind::Neg(value) => negate(span, self.expr(value, scopes)?),
            ExprKind::Not(value) => {
                Ok(Value::Bool(self.expr(value, scopes)? == Value::Bool(false)))
            }
            ExprKind::Binary(left, op, right) => {
                let left = self.expr(left, scopes)?;
                if (*op == Op::And && left == Value::Bool(false))
                    || (*op == Op::Or && left == Value::Bool(true))
                {
                    return Ok(left);
                }
                let right = self.expr(right, scopes)?;
                binary(span, *op, left, right)
            }
            ExprKind::Call(name, args) => {
                let args = args
                    .iter()
                    .map(|arg| self.expr(arg, scopes))
                    .collect::<Result<Vec<_>>>()?;
                self.call(span, name, args)
            }
        }
    }
}

pub(crate) fn binary(span: Span, op: Op, left: Value, right: Value) -> Result<Value> {
    let fail = |message| Diagnostic::new(span, message);
    if op == Op::Eq {
        return Ok(Value::Bool(left == right));
    }
    if op == Op::Ne {
        return Ok(Value::Bool(left != right));
    }
    match (left, right) {
        (Value::Int(a), Value::Int(b)) => {
            let result = match op {
                Op::Add => a.checked_add(b),
                Op::Sub => a.checked_sub(b),
                Op::Mul => a.checked_mul(b),
                Op::Div => a.checked_div(b),
                Op::Rem => a.checked_rem(b),
                Op::Lt => return Ok(Value::Bool(a < b)),
                Op::Le => return Ok(Value::Bool(a <= b)),
                Op::Gt => return Ok(Value::Bool(a > b)),
                Op::Ge => return Ok(Value::Bool(a >= b)),
                _ => return Err(fail("invalid integer operator")),
            };
            result.map(Value::Int).ok_or_else(|| {
                fail(if b == 0 && matches!(op, Op::Div | Op::Rem) {
                    "division by zero"
                } else {
                    "integer overflow"
                })
            })
        }
        (Value::Float(a), Value::Float(b)) => {
            let result = match op {
                Op::Add => a + b,
                Op::Sub => a - b,
                Op::Mul => a * b,
                Op::Div => a / b,
                Op::Rem => a % b,
                Op::Lt => return Ok(Value::Bool(a < b)),
                Op::Le => return Ok(Value::Bool(a <= b)),
                Op::Gt => return Ok(Value::Bool(a > b)),
                Op::Ge => return Ok(Value::Bool(a >= b)),
                _ => return Err(fail("invalid float operator")),
            };
            if result.is_finite() {
                Ok(Value::Float(result))
            } else {
                Err(fail("non-finite float result"))
            }
        }
        (Value::BigInt(a), Value::BigInt(b)) => {
            if let Some(value) = compare(op, a.cmp(&b)) {
                return Ok(value);
            }
            let result = match op {
                Op::Add => a.add(&b),
                Op::Sub => a.sub(&b),
                Op::Mul => a.mul(&b),
                Op::Div => a.div_rem(&b).map(|(q, _)| q),
                Op::Rem => a.div_rem(&b).map(|(_, r)| r),
                _ => return Err(fail("invalid bigint operator")),
            };
            result
                .map(|v| Value::BigInt(v.into()))
                .map_err(|e| Diagnostic::new(span, e))
        }
        (Value::Decimal(a), Value::Decimal(b)) => {
            if let Some(value) = compare(op, a.cmp(&b)) {
                return Ok(value);
            }
            let result = match op {
                Op::Add => a.add(&b),
                Op::Sub => a.sub(&b),
                Op::Mul => a.mul(&b),
                _ => {
                    return Err(fail(
                        "invalid decimal operator; use decimal.div with a scale",
                    ))
                }
            };
            result
                .map(|v| Value::Decimal(v.into()))
                .map_err(|e| Diagnostic::new(span, e))
        }
        (Value::Rational(a), Value::Rational(b)) => {
            if matches!(op, Op::Lt | Op::Le | Op::Gt | Op::Ge) {
                let order = a.compare(&b).map_err(|e| Diagnostic::new(span, e))?;
                return Ok(compare(op, order).expect("ordering operator"));
            }
            let result = match op {
                Op::Add => a.add(&b),
                Op::Sub => a.sub(&b),
                Op::Mul => a.mul(&b),
                Op::Div => a.div(&b),
                _ => return Err(fail("invalid rational operator")),
            };
            result
                .map(|v| Value::Rational(v.into()))
                .map_err(|e| Diagnostic::new(span, e))
        }
        (Value::Complex(a), Value::Complex(b)) => {
            let result = match op {
                Op::Add => a.plus(b),
                Op::Sub => a.minus(b),
                Op::Mul => a.times(b),
                Op::Div => a.over(b),
                _ => return Err(fail("invalid complex operator")),
            };
            result
                .map(Value::Complex)
                .map_err(|e| Diagnostic::new(span, e))
        }
        (Value::Matrix(a), Value::Matrix(b)) => {
            let result = match op {
                Op::Add => a.add(&b),
                Op::Sub => a.sub(&b),
                Op::Mul => a.mul(&b),
                _ => return Err(fail("invalid matrix operator")),
            };
            result
                .map(|v| Value::Matrix(v.into()))
                .map_err(|e| Diagnostic::new(span, e))
        }
        (Value::String(a), Value::String(b)) if op == Op::Add => {
            if a.len() + b.len() > MAX_OUTPUT {
                return Err(fail("string limit exceeded"));
            }
            Ok(Value::String(format!("{a}{b}").into()))
        }
        (Value::Bool(a), Value::Bool(b)) => match op {
            Op::And => Ok(Value::Bool(a && b)),
            Op::Or => Ok(Value::Bool(a || b)),
            _ => Err(fail("invalid boolean operator")),
        },
        _ => Err(fail("unsupported operand types")),
    }
}

pub(crate) fn negate(span: Span, value: Value) -> Result<Value> {
    match value {
        Value::Int(v) => v
            .checked_neg()
            .map(Value::Int)
            .ok_or_else(|| Diagnostic::new(span, "integer overflow")),
        Value::Float(v) => Ok(Value::Float(-v)),
        Value::BigInt(v) => Ok(Value::BigInt(v.neg().into())),
        Value::Decimal(v) => Ok(Value::Decimal(v.neg().into())),
        Value::Rational(v) => Ok(Value::Rational(v.neg().into())),
        Value::Complex(v) => Ok(Value::Complex(v.negated())),
        Value::Matrix(v) => v
            .scale(-1.0)
            .map(|v| Value::Matrix(v.into()))
            .map_err(|e| Diagnostic::new(span, e)),
        _ => Err(Diagnostic::new(span, "expected number")),
    }
}

fn compare(op: Op, ordering: std::cmp::Ordering) -> Option<Value> {
    use std::cmp::Ordering::*;
    Some(Value::Bool(match op {
        Op::Lt => ordering == Less,
        Op::Le => ordering != Greater,
        Op::Gt => ordering == Greater,
        Op::Ge => ordering != Less,
        _ => return None,
    }))
}
