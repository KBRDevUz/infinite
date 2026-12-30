//! Concrete operations for immutable bounded homogeneous arrays.
//! Shared by AST, IR VM and native source output.
use crate::{
    ast::{ArrayOp, Diagnostic, Result, Scalar, Span},
    value::{ArrayValue, Value},
};

type Outcome = std::result::Result<Value, String>;
fn array(value: &Value) -> std::result::Result<&[Value], String> {
    match value {
        Value::Array(a) => Ok(a.items()),
        _ => Err("expected array".into()),
    }
}
fn index(value: &Value, max: usize, inclusive: bool) -> std::result::Result<usize, String> {
    let Value::Int(n) = value else {
        return Err("expected int index".into());
    };
    let i = usize::try_from(*n).map_err(|_| "array index out of bounds")?;
    if i > max || (!inclusive && i == max) {
        return Err("array index out of bounds".into());
    }
    Ok(i)
}
fn make(element: Scalar, items: Vec<Value>) -> Outcome {
    Ok(Value::Array(ArrayValue::new(element, items)?.into()))
}
fn execute(op: ArrayOp, element: Scalar, args: Vec<Value>) -> Outcome {
    let (params, _) = op
        .signature(element, args.len())
        .ok_or("invalid array arguments or size limit")?;
    if args.iter().zip(params).any(|(v, t)| v.ty() != t) {
        return Err("array argument type mismatch".into());
    }
    if op == ArrayOp::New {
        return make(element, args);
    }
    if op == ArrayOp::Repeat {
        let n = index(&args[1], ArrayValue::MAX_LEN, true)?;
        return make(element, vec![args[0].clone(); n]);
    }
    let a = array(&args[0])?;
    let n = a.len();
    match op {
        ArrayOp::Len => Ok(Value::Int(n as i64)),
        ArrayOp::IsEmpty => Ok(Value::Bool(a.is_empty())),
        ArrayOp::Get => Ok(a[index(&args[1], n, false)?].clone()),
        ArrayOp::First => a.first().cloned().ok_or("empty array".into()),
        ArrayOp::Last => a.last().cloned().ok_or("empty array".into()),
        ArrayOp::Contains => Ok(Value::Bool(a.contains(&args[1]))),
        ArrayOp::IndexOf => Ok(Value::Int(
            a.iter()
                .position(|v| v == &args[1])
                .map_or(-1, |i| i as i64),
        )),
        ArrayOp::Count => Ok(Value::Int(
            a.iter().filter(|v| *v == &args[1]).count() as i64
        )),
        ArrayOp::Clear => make(element, Vec::new()),
        ArrayOp::Slice => {
            let lo = index(&args[1], n, true)?;
            let hi = index(&args[2], n, true)?;
            if lo > hi {
                return Err("array slice start exceeds end".into());
            }
            make(element, a[lo..hi].to_vec())
        }
        ArrayOp::Concat => {
            let b = array(&args[1])?;
            if n + b.len() > ArrayValue::MAX_LEN {
                return Err("array length limit exceeded".into());
            }
            make(element, a.iter().chain(b).cloned().collect())
        }
        _ => {
            let mut out = a.to_vec();
            match op {
                ArrayOp::Set => {
                    let i = index(&args[1], n, false)?;
                    out[i] = args[2].clone();
                }
                ArrayOp::Push => {
                    if n == ArrayValue::MAX_LEN {
                        return Err("array length limit exceeded".into());
                    }
                    out.push(args[1].clone());
                }
                ArrayOp::Pop => {
                    out.pop().ok_or("empty array")?;
                }
                ArrayOp::Remove => {
                    out.remove(index(&args[1], n, false)?);
                }
                ArrayOp::Insert => {
                    if n == ArrayValue::MAX_LEN {
                        return Err("array length limit exceeded".into());
                    }
                    out.insert(index(&args[1], n, true)?, args[2].clone());
                }
                ArrayOp::Reverse => out.reverse(),
                ArrayOp::Swap => out.swap(index(&args[1], n, false)?, index(&args[2], n, false)?),
                ArrayOp::Dedup => out.dedup(),
                _ => return Err("invalid array operation".into()),
            }
            make(element, out)
        }
    }
}
pub fn call(op: ArrayOp, element: Scalar, args: Vec<Value>, span: Span) -> Result<Value> {
    let (params, _) = op
        .signature(element, args.len())
        .ok_or_else(|| Diagnostic::new(span, "invalid array signature"))?;
    if args.iter().zip(params).any(|(v, t)| v.ty() != t) {
        return Err(Diagnostic::new(span, "array argument type mismatch"));
    }
    execute(op, element, args).map_err(|e| Diagnostic::domain(span, format!("{}: {e}", op.name())))
}
