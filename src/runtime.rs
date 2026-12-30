use crate::{
    ast::*,
    primitives::{binary, negate},
    stdlib,
    value::Value,
};
use std::collections::HashMap;

const LIMIT: usize = 200_000;
const MAX_OUTPUT: usize = 1_048_576;
type Scope = HashMap<String, Option<Value>>;

pub fn execute(program: &Program) -> Result<String> {
    let functions = program
        .functions
        .iter()
        .map(|f| (f.name.as_str(), f))
        .collect();
    let mut vm = Runtime {
        functions,
        records: &program.records,
        remaining: LIMIT,
        work: stdlib::BuiltinBudget::new(),
        depth: 0,
        output: String::new(),
    };
    vm.call(Span { line: 1, column: 1 }, "main", Vec::new())?;
    Ok(vm.output)
}

struct Runtime<'a> {
    functions: HashMap<&'a str, &'a Function>,
    records: &'a [RecordDef],
    remaining: usize,
    work: stdlib::BuiltinBudget,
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
        if let Some((builtin, recovering)) = stdlib::resolve(name) {
            return stdlib::invoke(builtin, recovering, args, &mut self.work, span);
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
            .zip(args.into_iter().map(Some))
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
                    scopes.last_mut().unwrap().insert(name.clone(), Some(value));
                }
                StmtKind::Assign(name, expr) => {
                    let value = self.expr(expr, scopes)?;
                    let slot = scopes
                        .iter_mut()
                        .rev()
                        .find_map(|scope| scope.get_mut(name))
                        .ok_or_else(|| Diagnostic::new(span, "undefined variable"))?;
                    *slot = Some(value);
                }
                StmtKind::Throw(expr) => {
                    let Value::String(message) = self.expr(expr, scopes)? else {
                        return Err(Diagnostic::new(span, "throw requires string"));
                    };
                    return Err(Diagnostic::domain(span, message.to_string()));
                }
                StmtKind::Print(expr) => {
                    let value = self.expr(expr, scopes)?;
                    let limit = MAX_OUTPUT
                        .checked_sub(self.output.len() + 1)
                        .ok_or_else(|| Diagnostic::new(span, "output limit exceeded"))?;
                    let text = value.render(limit).map_err(|e| Diagnostic::new(span, e))?;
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

    fn expr(&mut self, expr: &Expr, scopes: &mut Vec<Scope>) -> Result<Value> {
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
                .find_map(|s| s.get(name))
                .ok_or_else(|| Diagnostic::new(span, "undefined variable"))?
                .clone()
                .ok_or_else(|| Diagnostic::new(span, "use after move")),
            ExprKind::Move(name) => scopes
                .iter_mut()
                .rev()
                .find_map(|s| s.get_mut(name))
                .ok_or_else(|| Diagnostic::new(span, "undefined variable"))?
                .take()
                .ok_or_else(|| Diagnostic::new(span, "use after move")),
            ExprKind::RecordNew(id, args) => {
                let values = args
                    .iter()
                    .map(|arg| self.expr(arg, scopes))
                    .collect::<Result<Vec<_>>>()?;
                let record = &self.records[*id as usize];
                crate::value::RecordValue::create(*id, &record.name, &record.types(), values, span)
            }
            ExprKind::Member(base, name) | ExprKind::MemberSet(base, name, _) => {
                let base = self.expr(base, scopes)?;
                let Type::Record(id) = base.ty() else {
                    return Err(Diagnostic::new(span, "expected record"));
                };
                let (index, ty) = self.records[id as usize]
                    .field(name)
                    .expect("checked field");
                if let ExprKind::MemberSet(_, _, value) = &expr.kind {
                    let item = self.expr(value, scopes)?;
                    crate::value::RecordValue::set(base, id, index, item, span)
                } else {
                    crate::value::RecordValue::get(base, id, index, ty, span)
                }
            }
            ExprKind::Recover(body, binding, fallback) => match self.expr(body, scopes) {
                Err(error) if error.recoverable => {
                    if let Some(name) = binding {
                        // A catch binding shadows its outer name only inside the fallback.
                        scopes.push(Scope::from([(
                            name.clone(),
                            Some(Value::String(error.message.into())),
                        )]));
                        let value = self.expr(fallback, scopes);
                        scopes.pop();
                        value
                    } else {
                        self.expr(fallback, scopes)
                    }
                }
                outcome => outcome,
            },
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
            ExprKind::Index(array, index) | ExprKind::IndexSet(array, index, _) => {
                let array = self.expr(array, scopes)?;
                let Type::Array(element) = array.ty() else {
                    return Err(Diagnostic::new(span, "expected array"));
                };
                let index = self.expr(index, scopes)?;
                if let ExprKind::IndexSet(_, _, value) = &expr.kind {
                    let value = self.expr(value, scopes)?;
                    crate::collections::call(ArrayOp::Set, element, vec![array, index, value], span)
                } else {
                    crate::collections::call(ArrayOp::Get, element, vec![array, index], span)
                }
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
            ExprKind::GenericCall(..) => Err(Diagnostic::new(span, "unexpanded generic call")),
            ExprKind::Array(op, element, args) => {
                let values = args
                    .iter()
                    .map(|arg| self.expr(arg, scopes))
                    .collect::<Result<Vec<_>>>()?;
                crate::collections::call(*op, *element, values, span)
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
