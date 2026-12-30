//! Checked primitive rules shared by all execution backends.
use crate::{
    ast::{Diagnostic, Op, Result, Span},
    value::Value,
};
const MAX_OUTPUT: usize = 1_048_576;

pub(crate) fn binary(span: Span, op: Op, left: Value, right: Value) -> Result<Value> {
    if left.ty() != right.ty() || op.result_type(left.ty()).is_none() {
        return Err(Diagnostic::new(span, "invalid primitive operand types"));
    }
    let fail = |message| Diagnostic::domain(span, message);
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
                .map_err(|e| Diagnostic::domain(span, e))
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
                .map_err(|e| Diagnostic::domain(span, e))
        }
        (Value::Rational(a), Value::Rational(b)) => {
            if matches!(op, Op::Lt | Op::Le | Op::Gt | Op::Ge) {
                let order = a.compare(&b).map_err(|e| Diagnostic::domain(span, e))?;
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
                .map_err(|e| Diagnostic::domain(span, e))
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
                .map_err(|e| Diagnostic::domain(span, e))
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
                .map_err(|e| Diagnostic::domain(span, e))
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
            .ok_or_else(|| Diagnostic::domain(span, "integer overflow")),
        Value::Float(v) => Ok(Value::Float(-v)),
        Value::BigInt(v) => Ok(Value::BigInt(v.neg().into())),
        Value::Decimal(v) => Ok(Value::Decimal(v.neg().into())),
        Value::Rational(v) => Ok(Value::Rational(v.neg().into())),
        Value::Complex(v) => Ok(Value::Complex(v.negated())),
        Value::Matrix(v) => v
            .scale(-1.0)
            .map(|v| Value::Matrix(v.into()))
            .map_err(|e| Diagnostic::domain(span, e)),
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
