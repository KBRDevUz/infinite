//! Built-in signatures and implementations are a single registry.
use crate::{
    ast::{ArrayOp, Diagnostic, Scalar, Span, Type},
    value::Value,
};
use std::{collections::HashMap, fmt::Write, sync::OnceLock};

type Outcome = std::result::Result<Value, String>;

pub struct Builtin {
    pub name: &'static str,
    pub params: &'static [Type],
    pub result: Type,
    pub description: &'static str,
    pub run: fn(&[Value]) -> Outcome,
}

/// Conservative aggregate work guard for repeated heavy built-ins.
/// Units are policy weights, not CPU time or a complete memory sandbox.
pub struct BuiltinBudget {
    remaining: usize,
}

impl BuiltinBudget {
    pub fn new() -> Self {
        Self {
            remaining: 64_000_000,
        }
    }

    pub fn charge(&mut self, name: &str) -> std::result::Result<(), String> {
        let namespace = name.split_once('.').map_or("", |(namespace, _)| namespace);
        let cost = match namespace {
            "ode" => 4_000_000,
            "matrix" | "bigint" | "decimal" | "rational" => 100_000,
            "parallel" => 1_000_000,
            "special" | "dist" | "signal" | "robust" | "poly" | "numeric" => 50_000,
            "web" | "ui" | "text" => 65_536,
            _ => 1024,
        };
        self.remaining = self
            .remaining
            .checked_sub(cost)
            .ok_or_else(|| "built-in work budget exceeded".to_owned())?;
        Ok(())
    }
}

impl Default for BuiltinBudget {
    fn default() -> Self {
        Self::new()
    }
}

pub fn lookup(name: &str) -> Option<&'static Builtin> {
    static INDEX: OnceLock<HashMap<&'static str, &'static Builtin>> = OnceLock::new();
    INDEX
        .get_or_init(|| BUILTINS.iter().map(|entry| (entry.name, entry)).collect())
        .get(name)
        .copied()
}

/// A recovery call decorates an existing fixed-signature built-in with a
/// fallback value of the same type. It does not catch argument evaluation,
/// aggregate work-budget failures, process crashes, or foreign calls.
pub fn resolve(name: &str) -> Option<(&'static Builtin, bool)> {
    if let Some(name) = name.strip_prefix("try.") {
        lookup(name)
            .filter(|entry| entry.result != Type::Unit)
            .map(|entry| (entry, true))
    } else {
        lookup(name).map(|entry| (entry, false))
    }
}

pub fn signature(name: &str) -> Option<(Vec<Type>, Type)> {
    let (entry, recovering) = resolve(name)?;
    let mut params = entry.params.to_vec();
    if recovering {
        params.push(entry.result);
    }
    Some((params, entry.result))
}

pub fn invoke(
    entry: &Builtin,
    recovering: bool,
    mut args: Vec<Value>,
    budget: &mut BuiltinBudget,
    span: Span,
) -> crate::ast::Result<Value> {
    budget
        .charge(entry.name)
        .map_err(|e| Diagnostic::new(span, e))?;
    let fallback = if recovering {
        let fallback = args
            .pop()
            .ok_or_else(|| Diagnostic::new(span, "missing recovery fallback"))?;
        if fallback.ty() != entry.result {
            return Err(Diagnostic::new(span, "invalid recovery fallback type"));
        }
        Some(fallback)
    } else {
        None
    };
    if args.len() != entry.params.len()
        || args
            .iter()
            .zip(entry.params)
            .any(|(value, ty)| value.ty() != *ty)
    {
        return Err(Diagnostic::new(span, "invalid built-in argument types"));
    }
    match (entry.run)(&args) {
        Ok(value) if value.ty() == entry.result => Ok(value),
        Ok(_) => Err(Diagnostic::new(span, "built-in result type mismatch")),
        Err(error) => {
            fallback.ok_or_else(|| Diagnostic::domain(span, format!("{}: {error}", entry.name)))
        }
    }
}

pub fn catalog() -> String {
    let mut output = String::new();
    for item in BUILTINS {
        let params = item
            .params
            .iter()
            .map(Type::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(
            output,
            "{}({}) -> {} — {}",
            item.name, params, item.result, item.description
        )
        .unwrap();
    }
    for op in ArrayOp::ALL {
        if op == ArrayOp::New {
            writeln!(
                output,
                "array.new::<T>(T...) -> array<T> — Construct a bounded homogeneous array."
            )
            .unwrap();
        } else {
            let (params, result) = (0..=3)
                .find_map(|n| op.signature(Scalar::String, n))
                .expect("array signature");
            let render = |ty: Type| match ty {
                Type::String => "T".to_owned(),
                Type::Array(Scalar::String) => "array<T>".to_owned(),
                _ => ty.to_string(),
            };
            let parameters = params
                .into_iter()
                .map(render)
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(
                output,
                "{}::<T>({}) -> {} — Generic immutable array operation.",
                op.name(),
                parameters,
                render(result)
            )
            .unwrap();
        }
    }
    output
}

fn integer(a: &[Value], n: usize) -> std::result::Result<i64, String> {
    match a.get(n) {
        Some(Value::Int(v)) => Ok(*v),
        _ => Err("expected int".into()),
    }
}
fn float(a: &[Value], n: usize) -> std::result::Result<f64, String> {
    match a.get(n) {
        Some(Value::Float(v)) if v.is_finite() => Ok(*v),
        _ => Err("expected finite float".into()),
    }
}
fn boolean(a: &[Value], n: usize) -> std::result::Result<bool, String> {
    match a.get(n) {
        Some(Value::Bool(v)) => Ok(*v),
        _ => Err("expected bool".into()),
    }
}
fn text(a: &[Value], n: usize) -> std::result::Result<&str, String> {
    match a.get(n) {
        Some(Value::String(v)) => Ok(v),
        _ => Err("expected string".into()),
    }
}
fn floats(a: &[Value], n: usize) -> std::result::Result<&[f64], String> {
    match a.get(n) {
        Some(Value::Floats(v)) if v.len() <= 4096 && v.iter().all(|x| x.is_finite()) => Ok(v),
        _ => Err("expected bounded finite float vector".into()),
    }
}
fn finite(value: f64) -> Outcome {
    if value.is_finite() {
        Ok(Value::Float(value))
    } else {
        Err("invalid domain or non-finite result".into())
    }
}
fn checked(value: Option<i64>) -> Outcome {
    value
        .map(Value::Int)
        .ok_or_else(|| "integer overflow or invalid operation".into())
}
fn string(value: String) -> Outcome {
    if value.len() > 1_048_576 {
        Err("string size limit exceeded".into())
    } else {
        Ok(Value::String(value.into()))
    }
}
fn vector(values: Vec<f64>) -> Outcome {
    if values.len() > 4096 || values.iter().any(|v| !v.is_finite()) {
        Err("vector size or finite-value limit exceeded".into())
    } else {
        Ok(Value::Floats(values.into()))
    }
}
fn nonempty(values: &[f64]) -> std::result::Result<(), String> {
    if values.is_empty() {
        Err("empty vector".into())
    } else {
        Ok(())
    }
}
fn same_len(x: &[f64], y: &[f64]) -> std::result::Result<(), String> {
    if x.len() == y.len() {
        Ok(())
    } else {
        Err("vector lengths differ".into())
    }
}
fn nonnegative(values: &[f64]) -> std::result::Result<(), String> {
    if values.iter().any(|v| *v < 0.0) {
        Err("negative dimension or period".into())
    } else {
        Ok(())
    }
}
fn float_to_int(x: f64) -> Outcome {
    if !(-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&x) {
        return Err("int conversion out of range".into());
    }
    Ok(Value::Int(x.trunc() as i64))
}
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
fn lcm(x: i64, y: i64) -> Outcome {
    if x == 0 || y == 0 {
        return Ok(Value::Int(0));
    }
    let (a, b) = (x.unsigned_abs(), y.unsigned_abs());
    checked(
        (a / gcd(a, b))
            .checked_mul(b)
            .and_then(|v| i64::try_from(v).ok()),
    )
}
fn factorial(n: i64) -> Outcome {
    if !(0..=20).contains(&n) {
        return Err("factorial requires 0..20".into());
    }
    Ok(Value::Int((1..=n).product()))
}
fn fibonacci(n: i64) -> Outcome {
    if !(0..=92).contains(&n) {
        return Err("fibonacci requires 0..92".into());
    }
    let (mut a, mut b) = (0_u64, 1_u64);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    Ok(Value::Int(a as i64))
}
fn binomial(n: i64, k: i64) -> Outcome {
    if !(0..=10_000).contains(&n) || k < 0 || k > n {
        return Err("binomial requires 0 <= k <= n <= 10000".into());
    }
    let k = k.min(n - k);
    let mut result = 1_i128;
    for i in 1..=k {
        result = result * i128::from(n - k + i) / i128::from(i);
        if result > i128::from(i64::MAX) {
            return Err("binomial overflow".into());
        }
    }
    Ok(Value::Int(result as i64))
}
fn modular_pow(mut base: u64, mut exponent: u64, modulus: u64) -> u64 {
    let mut result = 1_u64;
    while exponent != 0 {
        if exponent & 1 != 0 {
            result = (u128::from(result) * u128::from(base) % u128::from(modulus)) as u64;
        }
        base = (u128::from(base) * u128::from(base) % u128::from(modulus)) as u64;
        exponent >>= 1;
    }
    result
}
fn prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for p in [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n == p {
            return true;
        }
        if n.checked_rem(p) == Some(0) {
            return false;
        }
    }
    let s = (n - 1).trailing_zeros();
    let d = (n - 1) >> s;
    'witness: for a in [2, 325, 9375, 28178, 450775, 9780504, 1795265022] {
        let a = a % n;
        if a == 0 {
            continue;
        }
        let mut x = modular_pow(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = (u128::from(x) * u128::from(x) % u128::from(n)) as u64;
            if x == n - 1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}
fn sum(values: &[f64]) -> std::result::Result<f64, String> {
    let mut total = 0.0_f64;
    let mut correction = 0.0_f64;
    for &value in values {
        let next = total + value;
        correction += if total.abs() >= value.abs() {
            (total - next) + value
        } else {
            (value - next) + total
        };
        total = next;
    }
    let value = total + correction;
    if value.is_finite() {
        Ok(value)
    } else {
        Err("sum overflow".into())
    }
}
fn mean(values: &[f64]) -> std::result::Result<f64, String> {
    nonempty(values)?;
    sum(&values
        .iter()
        .map(|v| v / values.len() as f64)
        .collect::<Vec<_>>())
}
fn extreme(values: &[f64], max: bool) -> std::result::Result<f64, String> {
    nonempty(values)?;
    Ok(values
        .iter()
        .copied()
        .reduce(|a, b| if max { a.max(b) } else { a.min(b) })
        .unwrap())
}
fn quantile(values: &[f64], q: f64) -> std::result::Result<f64, String> {
    nonempty(values)?;
    if !(0.0..=1.0).contains(&q) {
        return Err("quantile must be between 0 and 1".into());
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let pos = q * (sorted.len() - 1) as f64;
    let fraction = pos.fract();
    Ok(sorted[pos.floor() as usize] * (1.0 - fraction) + sorted[pos.ceil() as usize] * fraction)
}
fn variance(values: &[f64], sample: bool) -> std::result::Result<f64, String> {
    let center = mean(values)?;
    let n = values.len() - usize::from(sample);
    if n == 0 {
        return Err("sample requires at least two values".into());
    }
    sum(&values
        .iter()
        .map(|v| ((v - center) / (n as f64).sqrt()).powi(2))
        .collect::<Vec<_>>())
}
fn covariance(x: &[f64], y: &[f64]) -> std::result::Result<f64, String> {
    same_len(x, y)?;
    let a = mean(x)?;
    let b = mean(y)?;
    sum(&x
        .iter()
        .zip(y)
        .map(|(v, w)| (v - a) * (w - b) / x.len() as f64)
        .collect::<Vec<_>>())
}
fn range(start: f64, stop: f64, step: f64) -> Outcome {
    if step == 0.0 {
        return Err("step cannot be zero".into());
    }
    let mut values = Vec::new();
    for index in 0..=4096 {
        let value = start + step * f64::from(index);
        if (step > 0.0 && value >= stop) || (step < 0.0 && value <= stop) {
            return vector(values);
        }
        if !value.is_finite() || values.last() == Some(&value) {
            return Err("range cannot progress".into());
        }
        values.push(value);
    }
    Err("range exceeds 4096 elements".into())
}
fn payment(principal: f64, rate: f64, periods: f64) -> Outcome {
    nonnegative(&[principal])?;
    if rate <= -1.0 || periods < 1.0 || periods.fract() != 0.0 {
        return Err("invalid rate or periods".into());
    }
    if rate == 0.0 {
        finite(principal / periods)
    } else {
        finite(principal * rate / -(-periods * rate.ln_1p()).exp_m1())
    }
}
fn repeat(value: &str, count: i64) -> Outcome {
    let n = usize::try_from(count).map_err(|_| "negative or oversized repeat")?;
    if n > 1_048_576
        || value
            .len()
            .checked_mul(n)
            .is_none_or(|size| size > 1_048_576)
    {
        return Err("repeat exceeds size limit".into());
    }
    string(value.repeat(n))
}
fn slice(value: &str, start: i64, end: i64) -> Outcome {
    let start = usize::try_from(start).map_err(|_| "negative slice start")?;
    let end = usize::try_from(end).map_err(|_| "negative slice end")?;
    if start > end || end > value.chars().count() {
        return Err("slice out of bounds".into());
    }
    string(value.chars().skip(start).take(end - start).collect())
}
fn replace(value: &str, from: &str, to: &str) -> Outcome {
    if from.is_empty() {
        return Err("empty search string".into());
    }
    let count = value.matches(from).count();
    let size = value.len() - count * from.len();
    if count
        .checked_mul(to.len())
        .and_then(|n| size.checked_add(n))
        .is_none_or(|n| n > 1_048_576)
    {
        return Err("replacement exceeds size limit".into());
    }
    string(value.replace(from, to))
}

// Extended numeric constructors and accessors.
use crate::numeric::{
    bigint::BigInt, complex::Complex, decimal::Decimal, dist, ivp, matrix::Matrix, ode, polynomial,
    rational::Rational, robust, sampled, signal, special,
};
use std::cmp::Ordering;

fn big(a: &[Value], n: usize) -> std::result::Result<&BigInt, String> {
    match a.get(n) {
        Some(Value::BigInt(v)) => Ok(v),
        _ => Err("expected bigint".into()),
    }
}
fn decimal(a: &[Value], n: usize) -> std::result::Result<&Decimal, String> {
    match a.get(n) {
        Some(Value::Decimal(v)) => Ok(v),
        _ => Err("expected decimal".into()),
    }
}
fn matrix(a: &[Value], n: usize) -> std::result::Result<&Matrix, String> {
    match a.get(n) {
        Some(Value::Matrix(v)) => Ok(v),
        _ => Err("expected matrix".into()),
    }
}
fn big_value(value: BigInt) -> Outcome {
    Ok(Value::BigInt(value.into()))
}
fn decimal_value(value: Decimal) -> Outcome {
    Ok(Value::Decimal(value.into()))
}
fn matrix_value(value: Matrix) -> Outcome {
    Ok(Value::Matrix(value.into()))
}
fn index(value: i64) -> std::result::Result<usize, String> {
    usize::try_from(value).map_err(|_| "negative or oversized index/scale".into())
}
fn ordering_int(value: Ordering) -> i64 {
    match value {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}
fn big_factorial(n: i64) -> std::result::Result<BigInt, String> {
    if !(0..=1500).contains(&n) {
        return Err("factorial requires 0..1500".into());
    }
    let mut result = BigInt::one();
    for i in 2..=n {
        result = result.mul(&BigInt::from_i64(i))?;
    }
    Ok(result)
}
fn big_binomial(n: i64, k: i64) -> std::result::Result<BigInt, String> {
    if !(0..=10000).contains(&n) || k < 0 || k > n {
        return Err("binomial requires 0 <= k <= n <= 10000".into());
    }
    let k = k.min(n - k);
    let mut result = BigInt::one();
    for i in 1..=k {
        result = result
            .mul(&BigInt::from_i64(n - k + i))?
            .div_rem(&BigInt::from_i64(i))?
            .0;
    }
    Ok(result)
}

fn rat(a: &[Value], n: usize) -> std::result::Result<&Rational, String> {
    match a.get(n) {
        Some(Value::Rational(v)) => Ok(v),
        _ => Err("expected rational".into()),
    }
}
fn rat_value(value: Rational) -> Outcome {
    Ok(Value::Rational(value.into()))
}
fn cx(a: &[Value], n: usize) -> std::result::Result<Complex, String> {
    match a.get(n) {
        Some(Value::Complex(v)) => Ok(*v),
        _ => Err("expected complex".into()),
    }
}

pub static BUILTINS: &[Builtin] = &[
    Builtin {
        name: "math.abs",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 abs; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.abs())
        },
    },
    Builtin {
        name: "math.sqrt",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 sqrt; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.sqrt())
        },
    },
    Builtin {
        name: "math.cbrt",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 cbrt; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.cbrt())
        },
    },
    Builtin {
        name: "math.exp",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 exp; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.exp())
        },
    },
    Builtin {
        name: "math.exp2",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 exp2; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.exp2())
        },
    },
    Builtin {
        name: "math.expm1",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 expm1; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.exp_m1())
        },
    },
    Builtin {
        name: "math.ln",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 ln; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.ln())
        },
    },
    Builtin {
        name: "math.log2",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 log2; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.log2())
        },
    },
    Builtin {
        name: "math.log10",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 log10; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.log10())
        },
    },
    Builtin {
        name: "math.log1p",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 log1p; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.ln_1p())
        },
    },
    Builtin {
        name: "math.sin",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 sin; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.sin())
        },
    },
    Builtin {
        name: "math.cos",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 cos; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.cos())
        },
    },
    Builtin {
        name: "math.tan",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 tan; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.tan())
        },
    },
    Builtin {
        name: "math.asin",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 asin; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.asin())
        },
    },
    Builtin {
        name: "math.acos",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 acos; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.acos())
        },
    },
    Builtin {
        name: "math.atan",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 atan; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.atan())
        },
    },
    Builtin {
        name: "math.sinh",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 sinh; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.sinh())
        },
    },
    Builtin {
        name: "math.cosh",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 cosh; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.cosh())
        },
    },
    Builtin {
        name: "math.tanh",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 tanh; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.tanh())
        },
    },
    Builtin {
        name: "math.asinh",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 asinh; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.asinh())
        },
    },
    Builtin {
        name: "math.acosh",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 acosh; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.acosh())
        },
    },
    Builtin {
        name: "math.atanh",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 atanh; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.atanh())
        },
    },
    Builtin {
        name: "math.floor",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 floor; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.floor())
        },
    },
    Builtin {
        name: "math.ceil",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 ceil; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.ceil())
        },
    },
    Builtin {
        name: "math.round",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 round; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.round())
        },
    },
    Builtin {
        name: "math.trunc",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 trunc; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.trunc())
        },
    },
    Builtin {
        name: "math.fract",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 fract; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.fract())
        },
    },
    Builtin {
        name: "math.degrees",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 degrees; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.to_degrees())
        },
    },
    Builtin {
        name: "math.radians",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 radians; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.to_radians())
        },
    },
    Builtin {
        name: "math.reciprocal",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 reciprocal; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.recip())
        },
    },
    Builtin {
        name: "math.sign",
        params: &[Type::Float],
        result: Type::Float,
        description: "f64 sign; invalid/non-finite results error.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x.signum())
        },
    },
    Builtin {
        name: "math.pow",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Two-argument pow.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            finite(x.powf(y))
        },
    },
    Builtin {
        name: "math.log",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Two-argument log.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            finite(x.log(y))
        },
    },
    Builtin {
        name: "math.atan2",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Two-argument atan2.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            finite(x.atan2(y))
        },
    },
    Builtin {
        name: "math.hypot",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Two-argument hypot.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            finite(x.hypot(y))
        },
    },
    Builtin {
        name: "math.min",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Two-argument min.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            finite(x.min(y))
        },
    },
    Builtin {
        name: "math.max",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Two-argument max.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            finite(x.max(y))
        },
    },
    Builtin {
        name: "math.mod",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Two-argument mod.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            finite(x.rem_euclid(y))
        },
    },
    Builtin {
        name: "math.copy_sign",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Two-argument copy_sign.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            finite(x.copysign(y))
        },
    },
    Builtin {
        name: "math.pi",
        params: &[],
        result: Type::Float,
        description: "π constant.",
        run: |_| finite(std::f64::consts::PI),
    },
    Builtin {
        name: "math.e",
        params: &[],
        result: Type::Float,
        description: "Euler constant.",
        run: |_| finite(std::f64::consts::E),
    },
    Builtin {
        name: "math.tau",
        params: &[],
        result: Type::Float,
        description: "2π.",
        run: |_| finite(std::f64::consts::TAU),
    },
    Builtin {
        name: "math.clamp",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "Clamp value to ordered bounds.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            if y > z {
                Err("invalid bounds".into())
            } else {
                finite(x.clamp(y, z))
            }
        },
    },
    Builtin {
        name: "math.lerp",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "Linear interpolation (allows extrapolation).",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            finite(x * (1.0 - z) + y * z)
        },
    },
    Builtin {
        name: "math.fma",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "Fused multiply-add.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            finite(x.mul_add(y, z))
        },
    },
    Builtin {
        name: "math.approx",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Bool,
        description: "Absolute tolerance comparison.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            if z < 0.0 {
                Err("negative tolerance".into())
            } else {
                Ok(Value::Bool((x - y).abs() <= z))
            }
        },
    },
    Builtin {
        name: "math.square",
        params: &[Type::Float],
        result: Type::Float,
        description: "Square.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x * x)
        },
    },
    Builtin {
        name: "math.cube",
        params: &[Type::Float],
        result: Type::Float,
        description: "Cube.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x * x * x)
        },
    },
    Builtin {
        name: "math.percent",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Percentage of value.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            finite(x * y / 100.0)
        },
    },
    Builtin {
        name: "math.normalize",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "Map input from range to normalized coordinate.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            if y >= z {
                Err("invalid range".into())
            } else {
                finite((x - y) / (z - y))
            }
        },
    },
    Builtin {
        name: "math.smoothstep",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "Cubic interpolation with clamped coordinate.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            if y >= z {
                Err("invalid bounds".into())
            } else {
                let t = ((x - y) / (z - y)).clamp(0.0, 1.0);
                finite(t * t * (3.0 - 2.0 * t))
            }
        },
    },
    Builtin {
        name: "int.abs",
        params: &[Type::Int],
        result: Type::Int,
        description: "Checked integer operation.",
        run: |a| {
            let x = integer(a, 0)?;
            checked(x.checked_abs())
        },
    },
    Builtin {
        name: "int.neg",
        params: &[Type::Int],
        result: Type::Int,
        description: "Checked integer operation.",
        run: |a| {
            let x = integer(a, 0)?;
            checked(x.checked_neg())
        },
    },
    Builtin {
        name: "int.add",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Checked integer operation; overflow/zero divisor errors.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            checked(x.checked_add(y))
        },
    },
    Builtin {
        name: "int.sub",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Checked integer operation; overflow/zero divisor errors.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            checked(x.checked_sub(y))
        },
    },
    Builtin {
        name: "int.mul",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Checked integer operation; overflow/zero divisor errors.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            checked(x.checked_mul(y))
        },
    },
    Builtin {
        name: "int.div",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Checked integer operation; overflow/zero divisor errors.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            checked(x.checked_div(y))
        },
    },
    Builtin {
        name: "int.rem",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Checked integer operation; overflow/zero divisor errors.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            checked(x.checked_rem(y))
        },
    },
    Builtin {
        name: "int.div_euclid",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Checked integer operation; overflow/zero divisor errors.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            checked(x.checked_div_euclid(y))
        },
    },
    Builtin {
        name: "int.rem_euclid",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Checked integer operation; overflow/zero divisor errors.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            checked(x.checked_rem_euclid(y))
        },
    },
    Builtin {
        name: "int.min",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Integer minimum.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            Ok(Value::Int(x.min(y)))
        },
    },
    Builtin {
        name: "int.max",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Integer maximum.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            Ok(Value::Int(x.max(y)))
        },
    },
    Builtin {
        name: "int.pow",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Checked nonnegative integer power.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            checked(x.checked_pow(u32::try_from(y).map_err(|_| "invalid exponent")?))
        },
    },
    Builtin {
        name: "int.gcd",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Greatest common divisor.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            checked(i64::try_from(gcd(x.unsigned_abs(), y.unsigned_abs())).ok())
        },
    },
    Builtin {
        name: "int.lcm",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Least common multiple.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            lcm(x, y)
        },
    },
    Builtin {
        name: "int.factorial",
        params: &[Type::Int],
        result: Type::Int,
        description: "Checked factorial, 0..20.",
        run: |a| {
            let x = integer(a, 0)?;
            factorial(x)
        },
    },
    Builtin {
        name: "int.fibonacci",
        params: &[Type::Int],
        result: Type::Int,
        description: "Checked Fibonacci, 0..92.",
        run: |a| {
            let x = integer(a, 0)?;
            fibonacci(x)
        },
    },
    Builtin {
        name: "int.binomial",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Checked combination count; n at most 10000.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            binomial(x, y)
        },
    },
    Builtin {
        name: "int.is_prime",
        params: &[Type::Int],
        result: Type::Bool,
        description: "Deterministic primality test for nonnegative i64.",
        run: |a| {
            let x = integer(a, 0)?;
            Ok(Value::Bool(x >= 2 && prime(x as u64)))
        },
    },
    Builtin {
        name: "int.is_even",
        params: &[Type::Int],
        result: Type::Bool,
        description: "Parity.",
        run: |a| {
            let x = integer(a, 0)?;
            Ok(Value::Bool(x % 2 == 0))
        },
    },
    Builtin {
        name: "int.is_odd",
        params: &[Type::Int],
        result: Type::Bool,
        description: "Parity.",
        run: |a| {
            let x = integer(a, 0)?;
            Ok(Value::Bool(x % 2 != 0))
        },
    },
    Builtin {
        name: "bits.and",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Bitwise signed 64-bit.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            Ok(Value::Int(x & y))
        },
    },
    Builtin {
        name: "bits.or",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Bitwise signed 64-bit.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            Ok(Value::Int(x | y))
        },
    },
    Builtin {
        name: "bits.xor",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Bitwise signed 64-bit.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            Ok(Value::Int(x ^ y))
        },
    },
    Builtin {
        name: "bits.not",
        params: &[Type::Int],
        result: Type::Int,
        description: "Bitwise complement.",
        run: |a| {
            let x = integer(a, 0)?;
            Ok(Value::Int(!x))
        },
    },
    Builtin {
        name: "bits.count_ones",
        params: &[Type::Int],
        result: Type::Int,
        description: "Count bits.",
        run: |a| {
            let x = integer(a, 0)?;
            Ok(Value::Int(i64::from(x.count_ones())))
        },
    },
    Builtin {
        name: "bits.leading_zeros",
        params: &[Type::Int],
        result: Type::Int,
        description: "Count bits.",
        run: |a| {
            let x = integer(a, 0)?;
            Ok(Value::Int(i64::from(x.leading_zeros())))
        },
    },
    Builtin {
        name: "bits.trailing_zeros",
        params: &[Type::Int],
        result: Type::Int,
        description: "Count bits.",
        run: |a| {
            let x = integer(a, 0)?;
            Ok(Value::Int(i64::from(x.trailing_zeros())))
        },
    },
    Builtin {
        name: "bits.shl",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Bitwise left shift; shift 0..63 (bits may be discarded).",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            checked(x.checked_shl(u32::try_from(y).map_err(|_| "invalid shift")?))
        },
    },
    Builtin {
        name: "bits.shr",
        params: &[Type::Int, Type::Int],
        result: Type::Int,
        description: "Arithmetic right shift; shift 0..63.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            checked(x.checked_shr(u32::try_from(y).map_err(|_| "invalid shift")?))
        },
    },
    Builtin {
        name: "convert.float",
        params: &[Type::Int],
        result: Type::Float,
        description: "Convert i64 to f64 (large integers may round).",
        run: |a| {
            let x = integer(a, 0)?;
            finite(x as f64)
        },
    },
    Builtin {
        name: "convert.int",
        params: &[Type::Float],
        result: Type::Int,
        description: "Truncate f64 to i64 with range check.",
        run: |a| {
            let x = float(a, 0)?;
            float_to_int(x)
        },
    },
    Builtin {
        name: "convert.parse_int",
        params: &[Type::String],
        result: Type::Int,
        description: "Parse signed decimal integer.",
        run: |a| {
            let x = text(a, 0)?;
            x.parse::<i64>()
                .map(Value::Int)
                .map_err(|_| "invalid integer".into())
        },
    },
    Builtin {
        name: "convert.parse_float",
        params: &[Type::String],
        result: Type::Float,
        description: "Parse finite float.",
        run: |a| {
            let x = text(a, 0)?;
            finite(x.parse::<f64>().map_err(|_| "invalid float")?)
        },
    },
    Builtin {
        name: "convert.int_string",
        params: &[Type::Int],
        result: Type::String,
        description: "Format integer.",
        run: |a| {
            let x = integer(a, 0)?;
            string(x.to_string())
        },
    },
    Builtin {
        name: "convert.float_string",
        params: &[Type::Float],
        result: Type::String,
        description: "Format float.",
        run: |a| {
            let x = float(a, 0)?;
            string(x.to_string())
        },
    },
    Builtin {
        name: "list.len",
        params: &[Type::Floats],
        result: Type::Int,
        description: "Vector length.",
        run: |a| {
            let x = floats(a, 0)?;
            Ok(Value::Int(x.len() as i64))
        },
    },
    Builtin {
        name: "list.get",
        params: &[Type::Floats, Type::Int],
        result: Type::Float,
        description: "Get zero-based element.",
        run: |a| {
            let x = floats(a, 0)?;
            let y = integer(a, 1)?;
            finite(
                *x.get(usize::try_from(y).map_err(|_| "negative index")?)
                    .ok_or("index out of bounds")?,
            )
        },
    },
    Builtin {
        name: "list.sum",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Compensated sum.",
        run: |a| {
            let x = floats(a, 0)?;
            finite(sum(x)?)
        },
    },
    Builtin {
        name: "list.product",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Product (empty = 1).",
        run: |a| {
            let x = floats(a, 0)?;
            finite(x.iter().product())
        },
    },
    Builtin {
        name: "list.min",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Minimum, error on empty.",
        run: |a| {
            let x = floats(a, 0)?;
            finite(extreme(x, false)?)
        },
    },
    Builtin {
        name: "list.max",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Maximum, error on empty.",
        run: |a| {
            let x = floats(a, 0)?;
            finite(extreme(x, true)?)
        },
    },
    Builtin {
        name: "list.sort",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Sorted copy.",
        run: |a| {
            let x = floats(a, 0)?;
            let mut a = x.to_vec();
            a.sort_by(f64::total_cmp);
            vector(a)
        },
    },
    Builtin {
        name: "list.reverse",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Reversed copy.",
        run: |a| {
            let x = floats(a, 0)?;
            vector(x.iter().rev().copied().collect())
        },
    },
    Builtin {
        name: "list.push",
        params: &[Type::Floats, Type::Float],
        result: Type::Floats,
        description: "Append to copy.",
        run: |a| {
            let x = floats(a, 0)?;
            let y = float(a, 1)?;
            let mut a = x.to_vec();
            a.push(y);
            vector(a)
        },
    },
    Builtin {
        name: "list.concat",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Concatenate copies.",
        run: |a| {
            let x = floats(a, 0)?;
            let y = floats(a, 1)?;
            vector(x.iter().chain(y).copied().collect())
        },
    },
    Builtin {
        name: "list.scale",
        params: &[Type::Floats, Type::Float],
        result: Type::Floats,
        description: "Scale each element.",
        run: |a| {
            let x = floats(a, 0)?;
            let y = float(a, 1)?;
            vector(x.iter().map(|v| v * y).collect())
        },
    },
    Builtin {
        name: "list.add",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Element-wise addition.",
        run: |a| {
            let x = floats(a, 0)?;
            let y = floats(a, 1)?;
            same_len(x, y)?;
            vector(x.iter().zip(y).map(|(a, b)| a + b).collect())
        },
    },
    Builtin {
        name: "list.sub",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Element-wise subtraction.",
        run: |a| {
            let x = floats(a, 0)?;
            let y = floats(a, 1)?;
            same_len(x, y)?;
            vector(x.iter().zip(y).map(|(a, b)| a - b).collect())
        },
    },
    Builtin {
        name: "list.dot",
        params: &[Type::Floats, Type::Floats],
        result: Type::Float,
        description: "Dot product.",
        run: |a| {
            let x = floats(a, 0)?;
            let y = floats(a, 1)?;
            same_len(x, y)?;
            finite(sum(&x
                .iter()
                .zip(y)
                .map(|(a, b)| a * b)
                .collect::<Vec<_>>())?)
        },
    },
    Builtin {
        name: "list.norm",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Euclidean norm.",
        run: |a| {
            let x = floats(a, 0)?;
            finite(x.iter().fold(0.0_f64, |a, b| a.hypot(*b)))
        },
    },
    Builtin {
        name: "list.range",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Floats,
        description: "Half-open floating range; nonzero step, capped 4096.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            range(x, y, z)
        },
    },
    Builtin {
        name: "stats.mean",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Arithmetic mean.",
        run: |a| {
            let x = floats(a, 0)?;
            finite(mean(x)?)
        },
    },
    Builtin {
        name: "stats.median",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Median.",
        run: |a| {
            let x = floats(a, 0)?;
            finite(quantile(x, 0.5)?)
        },
    },
    Builtin {
        name: "stats.quantile",
        params: &[Type::Floats, Type::Float],
        result: Type::Float,
        description: "Linear interpolated quantile q in [0,1].",
        run: |a| {
            let x = floats(a, 0)?;
            let y = float(a, 1)?;
            finite(quantile(x, y)?)
        },
    },
    Builtin {
        name: "stats.variance",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Population variance.",
        run: |a| {
            let x = floats(a, 0)?;
            finite(variance(x, false)?)
        },
    },
    Builtin {
        name: "stats.sample_variance",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Sample variance.",
        run: |a| {
            let x = floats(a, 0)?;
            finite(variance(x, true)?)
        },
    },
    Builtin {
        name: "stats.stddev",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Population standard deviation.",
        run: |a| {
            let x = floats(a, 0)?;
            finite(variance(x, false)?.sqrt())
        },
    },
    Builtin {
        name: "stats.sample_stddev",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Sample standard deviation.",
        run: |a| {
            let x = floats(a, 0)?;
            finite(variance(x, true)?.sqrt())
        },
    },
    Builtin {
        name: "stats.range",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Max minus min.",
        run: |a| {
            let x = floats(a, 0)?;
            finite(extreme(x, true)? - extreme(x, false)?)
        },
    },
    Builtin {
        name: "stats.rms",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Root mean square.",
        run: |a| {
            let x = floats(a, 0)?;
            nonempty(x)?;
            finite(x.iter().fold(0.0_f64, |a, b| a.hypot(*b)) / (x.len() as f64).sqrt())
        },
    },
    Builtin {
        name: "stats.covariance",
        params: &[Type::Floats, Type::Floats],
        result: Type::Float,
        description: "Population covariance.",
        run: |a| {
            let x = floats(a, 0)?;
            let y = floats(a, 1)?;
            finite(covariance(x, y)?)
        },
    },
    Builtin {
        name: "stats.correlation",
        params: &[Type::Floats, Type::Floats],
        result: Type::Float,
        description: "Pearson correlation; nonzero variances.",
        run: |a| {
            let x = floats(a, 0)?;
            let y = floats(a, 1)?;
            let sx = variance(x, false)?.sqrt();
            let sy = variance(y, false)?.sqrt();
            finite(covariance(x, y)? / sx / sy)
        },
    },
    Builtin {
        name: "stats.weighted_mean",
        params: &[Type::Floats, Type::Floats],
        result: Type::Float,
        description: "Nonnegative weighted mean (positive total weight).",
        run: |a| {
            let x = floats(a, 0)?;
            let y = floats(a, 1)?;
            same_len(x, y)?;
            if y.iter().any(|w| *w < 0.0) {
                return Err("negative weight".into());
            }
            finite(sum(&x.iter().zip(y).map(|(a, b)| a * b).collect::<Vec<_>>())? / sum(y)?)
        },
    },
    Builtin {
        name: "stats.geometric_mean",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Geometric mean for positive values.",
        run: |a| {
            let x = floats(a, 0)?;
            nonempty(x)?;
            if x.iter().any(|v| *v <= 0.0) {
                return Err("positive values required".into());
            }
            finite((sum(&x.iter().map(|v| v.ln()).collect::<Vec<_>>())? / x.len() as f64).exp())
        },
    },
    Builtin {
        name: "stats.harmonic_mean",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Harmonic mean for positive values.",
        run: |a| {
            let x = floats(a, 0)?;
            nonempty(x)?;
            if x.iter().any(|v| *v <= 0.0) {
                return Err("positive values required".into());
            }
            finite(x.len() as f64 / sum(&x.iter().map(|v| v.recip()).collect::<Vec<_>>())?)
        },
    },
    Builtin {
        name: "geometry.circle_area",
        params: &[Type::Float],
        result: Type::Float,
        description: "Circle area; radius ≥ 0.",
        run: |a| {
            let x = float(a, 0)?;
            nonnegative(&[x])?;
            finite(std::f64::consts::PI * x * x)
        },
    },
    Builtin {
        name: "geometry.circle_perimeter",
        params: &[Type::Float],
        result: Type::Float,
        description: "Circle circumference.",
        run: |a| {
            let x = float(a, 0)?;
            nonnegative(&[x])?;
            finite(std::f64::consts::TAU * x)
        },
    },
    Builtin {
        name: "geometry.rectangle_area",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Rectangle area.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            nonnegative(&[x, y])?;
            finite(x * y)
        },
    },
    Builtin {
        name: "geometry.rectangle_perimeter",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Rectangle perimeter.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            nonnegative(&[x, y])?;
            finite(2.0 * (x + y))
        },
    },
    Builtin {
        name: "geometry.triangle_area",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Triangle area from base/height.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            nonnegative(&[x, y])?;
            finite(0.5 * x * y)
        },
    },
    Builtin {
        name: "geometry.sphere_volume",
        params: &[Type::Float],
        result: Type::Float,
        description: "Sphere volume.",
        run: |a| {
            let x = float(a, 0)?;
            nonnegative(&[x])?;
            finite(4.0 / 3.0 * std::f64::consts::PI * x * x * x)
        },
    },
    Builtin {
        name: "geometry.sphere_area",
        params: &[Type::Float],
        result: Type::Float,
        description: "Sphere surface area.",
        run: |a| {
            let x = float(a, 0)?;
            nonnegative(&[x])?;
            finite(4.0 * std::f64::consts::PI * x * x)
        },
    },
    Builtin {
        name: "geometry.cylinder_volume",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Cylinder volume.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            nonnegative(&[x, y])?;
            finite(std::f64::consts::PI * x * x * y)
        },
    },
    Builtin {
        name: "geometry.cone_volume",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Cone volume.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            nonnegative(&[x, y])?;
            finite(std::f64::consts::PI * x * x * y / 3.0)
        },
    },
    Builtin {
        name: "geometry.box_volume",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "Rectangular prism volume.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            nonnegative(&[x, y, z])?;
            finite(x * y * z)
        },
    },
    Builtin {
        name: "geometry.distance2",
        params: &[Type::Float, Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "2D point distance.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            let w = float(a, 3)?;
            finite((x - z).hypot(y - w))
        },
    },
    Builtin {
        name: "geometry.heron",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "Triangle area from valid sides.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            nonnegative(&[x, y, z])?;
            if x + y <= z || x + z <= y || y + z <= x {
                return Err("invalid triangle".into());
            }
            let s = (x + y + z) / 2.0;
            finite((s * (s - x) * (s - y) * (s - z)).sqrt())
        },
    },
    Builtin {
        name: "finance.simple_interest",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "Interest principal × decimal rate × periods.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            nonnegative(&[x, z])?;
            finite(x * y * z)
        },
    },
    Builtin {
        name: "finance.future_value",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "Compound future value, decimal per-period rate.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            nonnegative(&[x, z])?;
            if y <= -1.0 {
                return Err("rate must exceed -1".into());
            }
            finite(x * (1.0 + y).powf(z))
        },
    },
    Builtin {
        name: "finance.present_value",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "Discounted present value.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            nonnegative(&[x, z])?;
            if y <= -1.0 {
                return Err("rate must exceed -1".into());
            }
            finite(x / (1.0 + y).powf(z))
        },
    },
    Builtin {
        name: "finance.payment",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "Fixed-period payment, rate decimal; positive whole periods.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            let z = float(a, 2)?;
            payment(x, y, z)
        },
    },
    Builtin {
        name: "finance.npv",
        params: &[Type::Float, Type::Floats],
        result: Type::Float,
        description: "NPV with first cash flow at time zero.",
        run: |a| {
            let x = float(a, 0)?;
            let y = floats(a, 1)?;
            if x <= -1.0 {
                return Err("rate must exceed -1".into());
            }
            finite(sum(&y
                .iter()
                .enumerate()
                .map(|(i, v)| v / (1.0 + x).powi(i as i32))
                .collect::<Vec<_>>())?)
        },
    },
    Builtin {
        name: "finance.return_rate",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Simple fractional return.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            finite((y - x) / x)
        },
    },
    Builtin {
        name: "finance.percent_change",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Percentage change.",
        run: |a| {
            let x = float(a, 0)?;
            let y = float(a, 1)?;
            finite((y - x) / x * 100.0)
        },
    },
    Builtin {
        name: "units.c_to_f",
        params: &[Type::Float],
        result: Type::Float,
        description: "Unit conversion; temperature conversions are algebraic.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x * 1.8 + 32.0)
        },
    },
    Builtin {
        name: "units.f_to_c",
        params: &[Type::Float],
        result: Type::Float,
        description: "Unit conversion; temperature conversions are algebraic.",
        run: |a| {
            let x = float(a, 0)?;
            finite((x - 32.0) / 1.8)
        },
    },
    Builtin {
        name: "units.c_to_k",
        params: &[Type::Float],
        result: Type::Float,
        description: "Unit conversion; temperature conversions are algebraic.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x + 273.15)
        },
    },
    Builtin {
        name: "units.km_to_miles",
        params: &[Type::Float],
        result: Type::Float,
        description: "Unit conversion; temperature conversions are algebraic.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x / 1.609344)
        },
    },
    Builtin {
        name: "units.miles_to_km",
        params: &[Type::Float],
        result: Type::Float,
        description: "Unit conversion; temperature conversions are algebraic.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x * 1.609344)
        },
    },
    Builtin {
        name: "units.kg_to_lb",
        params: &[Type::Float],
        result: Type::Float,
        description: "Unit conversion; temperature conversions are algebraic.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x / 0.45359237)
        },
    },
    Builtin {
        name: "units.lb_to_kg",
        params: &[Type::Float],
        result: Type::Float,
        description: "Unit conversion; temperature conversions are algebraic.",
        run: |a| {
            let x = float(a, 0)?;
            finite(x * 0.45359237)
        },
    },
    Builtin {
        name: "text.len",
        params: &[Type::String],
        result: Type::Int,
        description: "Unicode scalar count (not grapheme count).",
        run: |a| {
            let x = text(a, 0)?;
            Ok(Value::Int(x.chars().count() as i64))
        },
    },
    Builtin {
        name: "text.bytes",
        params: &[Type::String],
        result: Type::Int,
        description: "UTF-8 byte count.",
        run: |a| {
            let x = text(a, 0)?;
            Ok(Value::Int(x.len() as i64))
        },
    },
    Builtin {
        name: "text.upper",
        params: &[Type::String],
        result: Type::String,
        description: "Unicode uppercase.",
        run: |a| {
            let x = text(a, 0)?;
            string(x.to_uppercase())
        },
    },
    Builtin {
        name: "text.lower",
        params: &[Type::String],
        result: Type::String,
        description: "Unicode lowercase.",
        run: |a| {
            let x = text(a, 0)?;
            string(x.to_lowercase())
        },
    },
    Builtin {
        name: "text.trim",
        params: &[Type::String],
        result: Type::String,
        description: "Trim whitespace.",
        run: |a| {
            let x = text(a, 0)?;
            string(x.trim().into())
        },
    },
    Builtin {
        name: "text.contains",
        params: &[Type::String, Type::String],
        result: Type::Bool,
        description: "Substring presence.",
        run: |a| {
            let x = text(a, 0)?;
            let y = text(a, 1)?;
            Ok(Value::Bool(x.contains(y)))
        },
    },
    Builtin {
        name: "text.starts_with",
        params: &[Type::String, Type::String],
        result: Type::Bool,
        description: "Prefix test.",
        run: |a| {
            let x = text(a, 0)?;
            let y = text(a, 1)?;
            Ok(Value::Bool(x.starts_with(y)))
        },
    },
    Builtin {
        name: "text.ends_with",
        params: &[Type::String, Type::String],
        result: Type::Bool,
        description: "Suffix test.",
        run: |a| {
            let x = text(a, 0)?;
            let y = text(a, 1)?;
            Ok(Value::Bool(x.ends_with(y)))
        },
    },
    Builtin {
        name: "text.repeat",
        params: &[Type::String, Type::Int],
        result: Type::String,
        description: "Repeat text with size check.",
        run: |a| {
            let x = text(a, 0)?;
            let y = integer(a, 1)?;
            repeat(x, y)
        },
    },
    Builtin {
        name: "text.slice",
        params: &[Type::String, Type::Int, Type::Int],
        result: Type::String,
        description: "Half-open Unicode scalar slice.",
        run: |a| {
            let x = text(a, 0)?;
            let y = integer(a, 1)?;
            let z = integer(a, 2)?;
            slice(x, y, z)
        },
    },
    Builtin {
        name: "text.replace",
        params: &[Type::String, Type::String, Type::String],
        result: Type::String,
        description: "Replace nonempty needle with size check.",
        run: |a| {
            let x = text(a, 0)?;
            let y = text(a, 1)?;
            let z = text(a, 2)?;
            replace(x, y, z)
        },
    },
    Builtin {
        name: "text.reverse",
        params: &[Type::String],
        result: Type::String,
        description: "Reverse Unicode scalars.",
        run: |a| {
            let x = text(a, 0)?;
            string(x.chars().rev().collect())
        },
    },
    Builtin {
        name: "bigint.parse",
        params: &[Type::String],
        result: Type::BigInt,
        description: "Parse signed base-10 integer (maximum 16384 digits).",
        run: |a| {
            let x = text(a, 0)?;
            big_value(BigInt::parse(x)?)
        },
    },
    Builtin {
        name: "bigint.from_int",
        params: &[Type::Int],
        result: Type::BigInt,
        description: "Convert checked int to bigint exactly.",
        run: |a| {
            let x = integer(a, 0)?;
            big_value(BigInt::from_i64(x))
        },
    },
    Builtin {
        name: "bigint.to_int",
        params: &[Type::BigInt],
        result: Type::Int,
        description: "Checked conversion to int64.",
        run: |a| {
            let x = big(a, 0)?;
            Ok(Value::Int(x.to_i64()?))
        },
    },
    Builtin {
        name: "bigint.to_string",
        params: &[Type::BigInt],
        result: Type::String,
        description: "Canonical base-10 representation.",
        run: |a| {
            let x = big(a, 0)?;
            string(x.to_string())
        },
    },
    Builtin {
        name: "bigint.abs",
        params: &[Type::BigInt],
        result: Type::BigInt,
        description: "Exact signed magnitude operation.",
        run: |a| {
            let x = big(a, 0)?;
            big_value(x.abs())
        },
    },
    Builtin {
        name: "bigint.neg",
        params: &[Type::BigInt],
        result: Type::BigInt,
        description: "Exact signed magnitude operation.",
        run: |a| {
            let x = big(a, 0)?;
            big_value(x.neg())
        },
    },
    Builtin {
        name: "bigint.add",
        params: &[Type::BigInt, Type::BigInt],
        result: Type::BigInt,
        description: "Exact checked arbitrary-precision operation.",
        run: |a| {
            let x = big(a, 0)?;
            let y = big(a, 1)?;
            big_value(x.add(y)?)
        },
    },
    Builtin {
        name: "bigint.sub",
        params: &[Type::BigInt, Type::BigInt],
        result: Type::BigInt,
        description: "Exact checked arbitrary-precision operation.",
        run: |a| {
            let x = big(a, 0)?;
            let y = big(a, 1)?;
            big_value(x.sub(y)?)
        },
    },
    Builtin {
        name: "bigint.mul",
        params: &[Type::BigInt, Type::BigInt],
        result: Type::BigInt,
        description: "Exact checked arbitrary-precision operation.",
        run: |a| {
            let x = big(a, 0)?;
            let y = big(a, 1)?;
            big_value(x.mul(y)?)
        },
    },
    Builtin {
        name: "bigint.gcd",
        params: &[Type::BigInt, Type::BigInt],
        result: Type::BigInt,
        description: "Exact checked arbitrary-precision operation.",
        run: |a| {
            let x = big(a, 0)?;
            let y = big(a, 1)?;
            big_value(x.gcd(y)?)
        },
    },
    Builtin {
        name: "bigint.div",
        params: &[Type::BigInt, Type::BigInt],
        result: Type::BigInt,
        description: "Integer quotient truncating toward zero.",
        run: |a| {
            let x = big(a, 0)?;
            let y = big(a, 1)?;
            big_value(x.div_rem(y)?.0)
        },
    },
    Builtin {
        name: "bigint.rem",
        params: &[Type::BigInt, Type::BigInt],
        result: Type::BigInt,
        description: "Remainder with dividend sign.",
        run: |a| {
            let x = big(a, 0)?;
            let y = big(a, 1)?;
            big_value(x.div_rem(y)?.1)
        },
    },
    Builtin {
        name: "bigint.lcm",
        params: &[Type::BigInt, Type::BigInt],
        result: Type::BigInt,
        description: "Nonnegative least common multiple.",
        run: |a| {
            let x = big(a, 0)?;
            let y = big(a, 1)?;
            if x.is_zero() || y.is_zero() {
                big_value(BigInt::zero())
            } else {
                big_value(x.div_rem(&x.gcd(y)?)?.0.mul(y)?.abs())
            }
        },
    },
    Builtin {
        name: "bigint.pow",
        params: &[Type::BigInt, Type::Int],
        result: Type::BigInt,
        description: "Integer exponentiation, 0..4096, digit cap applies.",
        run: |a| {
            let x = big(a, 0)?;
            let y = integer(a, 1)?;
            big_value(x.pow(u32::try_from(y).map_err(|_| "invalid exponent")?)?)
        },
    },
    Builtin {
        name: "bigint.digits",
        params: &[Type::BigInt],
        result: Type::Int,
        description: "Count magnitude digits.",
        run: |a| {
            let x = big(a, 0)?;
            Ok(Value::Int(x.digits() as i64))
        },
    },
    Builtin {
        name: "bigint.sign",
        params: &[Type::BigInt],
        result: Type::Int,
        description: "Sign -1, 0 or 1.",
        run: |a| {
            let x = big(a, 0)?;
            Ok(Value::Int(ordering_int(x.cmp(&BigInt::zero()))))
        },
    },
    Builtin {
        name: "bigint.is_zero",
        params: &[Type::BigInt],
        result: Type::Bool,
        description: "Canonical zero check.",
        run: |a| {
            let x = big(a, 0)?;
            Ok(Value::Bool(x.is_zero()))
        },
    },
    Builtin {
        name: "bigint.is_even",
        params: &[Type::BigInt],
        result: Type::Bool,
        description: "Parity.",
        run: |a| {
            let x = big(a, 0)?;
            Ok(Value::Bool(!x.is_odd()))
        },
    },
    Builtin {
        name: "bigint.cmp",
        params: &[Type::BigInt, Type::BigInt],
        result: Type::Int,
        description: "Exact three-way comparison.",
        run: |a| {
            let x = big(a, 0)?;
            let y = big(a, 1)?;
            Ok(Value::Int(ordering_int(x.cmp(y))))
        },
    },
    Builtin {
        name: "bigint.min",
        params: &[Type::BigInt, Type::BigInt],
        result: Type::BigInt,
        description: "Minimum.",
        run: |a| {
            let x = big(a, 0)?;
            let y = big(a, 1)?;
            big_value(x.min(y).clone())
        },
    },
    Builtin {
        name: "bigint.max",
        params: &[Type::BigInt, Type::BigInt],
        result: Type::BigInt,
        description: "Maximum.",
        run: |a| {
            let x = big(a, 0)?;
            let y = big(a, 1)?;
            big_value(x.max(y).clone())
        },
    },
    Builtin {
        name: "bigint.factorial",
        params: &[Type::Int],
        result: Type::BigInt,
        description: "Factorial (0..1500, digit cap applies).",
        run: |a| {
            let x = integer(a, 0)?;
            big_value(big_factorial(x)?)
        },
    },
    Builtin {
        name: "bigint.binomial",
        params: &[Type::Int, Type::Int],
        result: Type::BigInt,
        description: "Combination count (n≤10000, digit cap applies).",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            big_value(big_binomial(x, y)?)
        },
    },
    Builtin {
        name: "decimal.parse",
        params: &[Type::String],
        result: Type::Decimal,
        description: "Parse finite decimal without exponent; canonical trailing zeros removed.",
        run: |a| {
            let x = text(a, 0)?;
            decimal_value(Decimal::parse(x)?)
        },
    },
    Builtin {
        name: "decimal.from_int",
        params: &[Type::Int],
        result: Type::Decimal,
        description: "Exact integer-to-decimal conversion.",
        run: |a| {
            let x = integer(a, 0)?;
            decimal_value(Decimal::from_bigint(BigInt::from_i64(x)))
        },
    },
    Builtin {
        name: "decimal.from_bigint",
        params: &[Type::BigInt],
        result: Type::Decimal,
        description: "Exact bigint-to-decimal conversion.",
        run: |a| {
            let x = big(a, 0)?;
            decimal_value(Decimal::from_bigint(x.clone()))
        },
    },
    Builtin {
        name: "decimal.to_string",
        params: &[Type::Decimal],
        result: Type::String,
        description: "Canonical decimal text.",
        run: |a| {
            let x = decimal(a, 0)?;
            string(x.to_string())
        },
    },
    Builtin {
        name: "decimal.abs",
        params: &[Type::Decimal],
        result: Type::Decimal,
        description: "Exact sign operation.",
        run: |a| {
            let x = decimal(a, 0)?;
            decimal_value(x.abs())
        },
    },
    Builtin {
        name: "decimal.neg",
        params: &[Type::Decimal],
        result: Type::Decimal,
        description: "Exact sign operation.",
        run: |a| {
            let x = decimal(a, 0)?;
            decimal_value(x.neg())
        },
    },
    Builtin {
        name: "decimal.add",
        params: &[Type::Decimal, Type::Decimal],
        result: Type::Decimal,
        description: "Exact decimal operation within coefficient and scale bounds.",
        run: |a| {
            let x = decimal(a, 0)?;
            let y = decimal(a, 1)?;
            decimal_value(x.add(y)?)
        },
    },
    Builtin {
        name: "decimal.sub",
        params: &[Type::Decimal, Type::Decimal],
        result: Type::Decimal,
        description: "Exact decimal operation within coefficient and scale bounds.",
        run: |a| {
            let x = decimal(a, 0)?;
            let y = decimal(a, 1)?;
            decimal_value(x.sub(y)?)
        },
    },
    Builtin {
        name: "decimal.mul",
        params: &[Type::Decimal, Type::Decimal],
        result: Type::Decimal,
        description: "Exact decimal operation within coefficient and scale bounds.",
        run: |a| {
            let x = decimal(a, 0)?;
            let y = decimal(a, 1)?;
            decimal_value(x.mul(y)?)
        },
    },
    Builtin {
        name: "decimal.div",
        params: &[Type::Decimal, Type::Decimal, Type::Int],
        result: Type::Decimal,
        description: "Division rounded half-even to requested number of fraction digits.",
        run: |a| {
            let x = decimal(a, 0)?;
            let y = decimal(a, 1)?;
            let z = integer(a, 2)?;
            decimal_value(x.div(y, index(z)?)?)
        },
    },
    Builtin {
        name: "decimal.round",
        params: &[Type::Decimal, Type::Int],
        result: Type::Decimal,
        description: "Round half-even to requested fractional scale.",
        run: |a| {
            let x = decimal(a, 0)?;
            let y = integer(a, 1)?;
            decimal_value(x.round(index(y)?)?)
        },
    },
    Builtin {
        name: "decimal.scale",
        params: &[Type::Decimal],
        result: Type::Int,
        description: "Canonical fraction digits.",
        run: |a| {
            let x = decimal(a, 0)?;
            Ok(Value::Int(x.scale() as i64))
        },
    },
    Builtin {
        name: "decimal.trunc",
        params: &[Type::Decimal],
        result: Type::BigInt,
        description: "Truncate toward zero to bigint.",
        run: |a| {
            let x = decimal(a, 0)?;
            big_value(x.trunc()?)
        },
    },
    Builtin {
        name: "decimal.is_zero",
        params: &[Type::Decimal],
        result: Type::Bool,
        description: "Canonical zero check.",
        run: |a| {
            let x = decimal(a, 0)?;
            Ok(Value::Bool(x.is_zero()))
        },
    },
    Builtin {
        name: "decimal.cmp",
        params: &[Type::Decimal, Type::Decimal],
        result: Type::Int,
        description: "Exact three-way comparison.",
        run: |a| {
            let x = decimal(a, 0)?;
            let y = decimal(a, 1)?;
            Ok(Value::Int(ordering_int(x.cmp(y))))
        },
    },
    Builtin {
        name: "decimal.sign",
        params: &[Type::Decimal],
        result: Type::Int,
        description: "Sign -1, 0 or 1.",
        run: |a| {
            let x = decimal(a, 0)?;
            Ok(Value::Int(ordering_int(
                x.cmp(&Decimal::from_bigint(BigInt::zero())),
            )))
        },
    },
    Builtin {
        name: "decimal.min",
        params: &[Type::Decimal, Type::Decimal],
        result: Type::Decimal,
        description: "Minimum.",
        run: |a| {
            let x = decimal(a, 0)?;
            let y = decimal(a, 1)?;
            decimal_value(x.min(y).clone())
        },
    },
    Builtin {
        name: "decimal.max",
        params: &[Type::Decimal, Type::Decimal],
        result: Type::Decimal,
        description: "Maximum.",
        run: |a| {
            let x = decimal(a, 0)?;
            let y = decimal(a, 1)?;
            decimal_value(x.max(y).clone())
        },
    },
    Builtin {
        name: "matrix.new",
        params: &[Type::Int, Type::Int, Type::Floats],
        result: Type::Matrix,
        description: "Create row-major finite matrix, dimensions 1..128; input vector max 4096.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            let z = floats(a, 2)?;
            matrix_value(Matrix::new(index(x)?, index(y)?, z.to_vec())?)
        },
    },
    Builtin {
        name: "matrix.zeros",
        params: &[Type::Int, Type::Int],
        result: Type::Matrix,
        description: "Zero matrix.",
        run: |a| {
            let x = integer(a, 0)?;
            let y = integer(a, 1)?;
            matrix_value(Matrix::zeros(index(x)?, index(y)?)?)
        },
    },
    Builtin {
        name: "matrix.identity",
        params: &[Type::Int],
        result: Type::Matrix,
        description: "Identity matrix.",
        run: |a| {
            let x = integer(a, 0)?;
            matrix_value(Matrix::identity(index(x)?)?)
        },
    },
    Builtin {
        name: "matrix.diagonal",
        params: &[Type::Floats],
        result: Type::Matrix,
        description: "Construct diagonal matrix.",
        run: |a| {
            let x = floats(a, 0)?;
            matrix_value(Matrix::diagonal(x)?)
        },
    },
    Builtin {
        name: "matrix.rows",
        params: &[Type::Matrix],
        result: Type::Int,
        description: "Row count.",
        run: |a| {
            let x = matrix(a, 0)?;
            Ok(Value::Int(x.rows() as i64))
        },
    },
    Builtin {
        name: "matrix.cols",
        params: &[Type::Matrix],
        result: Type::Int,
        description: "Column count.",
        run: |a| {
            let x = matrix(a, 0)?;
            Ok(Value::Int(x.cols() as i64))
        },
    },
    Builtin {
        name: "matrix.get",
        params: &[Type::Matrix, Type::Int, Type::Int],
        result: Type::Float,
        description: "Zero-based row and column.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = integer(a, 1)?;
            let z = integer(a, 2)?;
            finite(x.get(index(y)?, index(z)?)?)
        },
    },
    Builtin {
        name: "matrix.set",
        params: &[Type::Matrix, Type::Int, Type::Int, Type::Float],
        result: Type::Matrix,
        description: "Return new matrix with one cell replaced.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = integer(a, 1)?;
            let z = integer(a, 2)?;
            let w = float(a, 3)?;
            matrix_value(x.set(index(y)?, index(z)?, w)?)
        },
    },
    Builtin {
        name: "matrix.transpose",
        params: &[Type::Matrix],
        result: Type::Matrix,
        description: "Transpose.",
        run: |a| {
            let x = matrix(a, 0)?;
            matrix_value(x.transpose())
        },
    },
    Builtin {
        name: "matrix.add",
        params: &[Type::Matrix, Type::Matrix],
        result: Type::Matrix,
        description: "Shape-checked finite matrix add.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = matrix(a, 1)?;
            matrix_value(x.add(y)?)
        },
    },
    Builtin {
        name: "matrix.sub",
        params: &[Type::Matrix, Type::Matrix],
        result: Type::Matrix,
        description: "Shape-checked finite matrix sub.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = matrix(a, 1)?;
            matrix_value(x.sub(y)?)
        },
    },
    Builtin {
        name: "matrix.mul",
        params: &[Type::Matrix, Type::Matrix],
        result: Type::Matrix,
        description: "Shape-checked finite matrix mul.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = matrix(a, 1)?;
            matrix_value(x.mul(y)?)
        },
    },
    Builtin {
        name: "parallel.matrix_mul",
        params: &[Type::Matrix, Type::Matrix, Type::Int],
        result: Type::Matrix,
        description: "Multiply matrices in up to eight scoped worker threads.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = matrix(a, 1)?;
            matrix_value(x.mul_parallel(y, index(integer(a, 2)?)?)?)
        },
    },
    Builtin {
        name: "matrix.hadamard",
        params: &[Type::Matrix, Type::Matrix],
        result: Type::Matrix,
        description: "Shape-checked finite matrix hadamard.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = matrix(a, 1)?;
            matrix_value(x.hadamard(y)?)
        },
    },
    Builtin {
        name: "matrix.scale",
        params: &[Type::Matrix, Type::Float],
        result: Type::Matrix,
        description: "Scalar multiplication.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = float(a, 1)?;
            matrix_value(x.scale(y)?)
        },
    },
    Builtin {
        name: "matrix.mul_vector",
        params: &[Type::Matrix, Type::Floats],
        result: Type::Floats,
        description: "Matrix by column vector.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = floats(a, 1)?;
            vector(x.mul_vector(y)?)
        },
    },
    Builtin {
        name: "matrix.trace",
        params: &[Type::Matrix],
        result: Type::Float,
        description: "Square-matrix trace.",
        run: |a| {
            let x = matrix(a, 0)?;
            finite(x.trace()?)
        },
    },
    Builtin {
        name: "matrix.norm",
        params: &[Type::Matrix],
        result: Type::Float,
        description: "Frobenius norm.",
        run: |a| {
            let x = matrix(a, 0)?;
            finite(x.norm()?)
        },
    },
    Builtin {
        name: "matrix.sum",
        params: &[Type::Matrix],
        result: Type::Float,
        description: "Sum of entries.",
        run: |a| {
            let x = matrix(a, 0)?;
            finite(x.sum()?)
        },
    },
    Builtin {
        name: "matrix.mean",
        params: &[Type::Matrix],
        result: Type::Float,
        description: "Mean of entries.",
        run: |a| {
            let x = matrix(a, 0)?;
            finite(x.sum()? / x.data().len() as f64)
        },
    },
    Builtin {
        name: "matrix.det",
        params: &[Type::Matrix],
        result: Type::Float,
        description: "Determinant by partial pivoting.",
        run: |a| {
            let x = matrix(a, 0)?;
            finite(x.determinant()?)
        },
    },
    Builtin {
        name: "matrix.solve",
        params: &[Type::Matrix, Type::Matrix],
        result: Type::Matrix,
        description: "Solve AX=B via partial-pivot Gauss-Jordan elimination.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = matrix(a, 1)?;
            matrix_value(x.solve(y)?)
        },
    },
    Builtin {
        name: "matrix.inverse",
        params: &[Type::Matrix],
        result: Type::Matrix,
        description: "Inverse of nonsingular square matrix.",
        run: |a| {
            let x = matrix(a, 0)?;
            matrix_value(x.inverse()?)
        },
    },
    Builtin {
        name: "matrix.rank",
        params: &[Type::Matrix, Type::Float],
        result: Type::Int,
        description: "Numerical rank at explicit nonnegative absolute tolerance.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = float(a, 1)?;
            Ok(Value::Int(x.rank(y)? as i64))
        },
    },
    Builtin {
        name: "matrix.pow",
        params: &[Type::Matrix, Type::Int],
        result: Type::Matrix,
        description: "Square matrix exponent 0..64.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = integer(a, 1)?;
            matrix_value(x.power(u32::try_from(y).map_err(|_| "invalid exponent")?)?)
        },
    },
    Builtin {
        name: "matrix.flatten",
        params: &[Type::Matrix],
        result: Type::Floats,
        description: "Row-major vector copy (max 4096 elements).",
        run: |a| {
            let x = matrix(a, 0)?;
            vector(x.data().to_vec())
        },
    },
    Builtin {
        name: "matrix.row",
        params: &[Type::Matrix, Type::Int],
        result: Type::Floats,
        description: "Copy selected row.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = integer(a, 1)?;
            vector(
                (0..x.cols())
                    .map(|c| x.get(index(y)?, c))
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            )
        },
    },
    Builtin {
        name: "matrix.col",
        params: &[Type::Matrix, Type::Int],
        result: Type::Floats,
        description: "Copy selected column.",
        run: |a| {
            let x = matrix(a, 0)?;
            let y = integer(a, 1)?;
            vector(
                (0..x.rows())
                    .map(|r| x.get(r, index(y)?))
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            )
        },
    },
    Builtin {
        name: "rational.new",
        params: &[Type::BigInt, Type::BigInt],
        result: Type::Rational,
        description: "Reduce exact bigint numerator and denominator.",
        run: |a| rat_value(Rational::new(big(a, 0)?.clone(), big(a, 1)?.clone())?),
    },
    Builtin {
        name: "rational.from_int",
        params: &[Type::Int, Type::Int],
        result: Type::Rational,
        description: "Construct and reduce a fraction of checked integers.",
        run: |a| {
            rat_value(Rational::new(
                BigInt::from_i64(integer(a, 0)?),
                BigInt::from_i64(integer(a, 1)?),
            )?)
        },
    },
    Builtin {
        name: "rational.from_bigint",
        params: &[Type::BigInt],
        result: Type::Rational,
        description: "Convert bigint to an exact fraction with denominator one.",
        run: |a| rat_value(Rational::from_bigint(big(a, 0)?.clone())),
    },
    Builtin {
        name: "rational.from_decimal",
        params: &[Type::Decimal],
        result: Type::Rational,
        description: "Convert a bounded decimal exactly.",
        run: |a| rat_value(Rational::from_decimal(decimal(a, 0)?)?),
    },
    Builtin {
        name: "rational.parse",
        params: &[Type::String],
        result: Type::Rational,
        description: "Parse an integer or numerator/denominator.",
        run: |a| rat_value(Rational::parse(text(a, 0)?)?),
    },
    Builtin {
        name: "rational.numerator",
        params: &[Type::Rational],
        result: Type::BigInt,
        description: "Return canonical numerator.",
        run: |a| big_value(rat(a, 0)?.numerator().clone()),
    },
    Builtin {
        name: "rational.denominator",
        params: &[Type::Rational],
        result: Type::BigInt,
        description: "Return canonical denominator.",
        run: |a| big_value(rat(a, 0)?.denominator().clone()),
    },
    Builtin {
        name: "rational.to_string",
        params: &[Type::Rational],
        result: Type::String,
        description: "Canonical numerator/denominator text.",
        run: |a| string(rat(a, 0)?.to_string()),
    },
    Builtin {
        name: "rational.abs",
        params: &[Type::Rational],
        result: Type::Rational,
        description: "Exact abs.",
        run: |a| rat_value(rat(a, 0)?.abs()),
    },
    Builtin {
        name: "rational.neg",
        params: &[Type::Rational],
        result: Type::Rational,
        description: "Exact neg.",
        run: |a| rat_value(rat(a, 0)?.neg()),
    },
    Builtin {
        name: "rational.add",
        params: &[Type::Rational, Type::Rational],
        result: Type::Rational,
        description: "Exact reduced rational add.",
        run: |a| rat_value(rat(a, 0)?.add(rat(a, 1)?)?),
    },
    Builtin {
        name: "rational.sub",
        params: &[Type::Rational, Type::Rational],
        result: Type::Rational,
        description: "Exact reduced rational sub.",
        run: |a| rat_value(rat(a, 0)?.sub(rat(a, 1)?)?),
    },
    Builtin {
        name: "rational.mul",
        params: &[Type::Rational, Type::Rational],
        result: Type::Rational,
        description: "Exact reduced rational mul.",
        run: |a| rat_value(rat(a, 0)?.mul(rat(a, 1)?)?),
    },
    Builtin {
        name: "rational.div",
        params: &[Type::Rational, Type::Rational],
        result: Type::Rational,
        description: "Exact reduced rational div.",
        run: |a| rat_value(rat(a, 0)?.div(rat(a, 1)?)?),
    },
    Builtin {
        name: "rational.reciprocal",
        params: &[Type::Rational],
        result: Type::Rational,
        description: "Multiplicative inverse; zero is invalid.",
        run: |a| rat_value(rat(a, 0)?.reciprocal()?),
    },
    Builtin {
        name: "rational.pow",
        params: &[Type::Rational, Type::Int],
        result: Type::Rational,
        description: "Integer power from -4096 to 4096.",
        run: |a| rat_value(rat(a, 0)?.pow(integer(a, 1)?)?),
    },
    Builtin {
        name: "rational.trunc",
        params: &[Type::Rational],
        result: Type::BigInt,
        description: "Exact integer trunc.",
        run: |a| big_value(rat(a, 0)?.trunc()?),
    },
    Builtin {
        name: "rational.floor",
        params: &[Type::Rational],
        result: Type::BigInt,
        description: "Exact integer floor.",
        run: |a| big_value(rat(a, 0)?.floor()?),
    },
    Builtin {
        name: "rational.ceil",
        params: &[Type::Rational],
        result: Type::BigInt,
        description: "Exact integer ceil.",
        run: |a| big_value(rat(a, 0)?.ceil()?),
    },
    Builtin {
        name: "rational.to_decimal",
        params: &[Type::Rational, Type::Int],
        result: Type::Decimal,
        description: "Convert with explicit scale and half-even rounding.",
        run: |a| decimal_value(rat(a, 0)?.to_decimal(index(integer(a, 1)?)?)?),
    },
    Builtin {
        name: "rational.is_zero",
        params: &[Type::Rational],
        result: Type::Bool,
        description: "Test exact zero.",
        run: |a| Ok(Value::Bool(rat(a, 0)?.is_zero())),
    },
    Builtin {
        name: "rational.is_integer",
        params: &[Type::Rational],
        result: Type::Bool,
        description: "Test denominator one.",
        run: |a| Ok(Value::Bool(rat(a, 0)?.is_integer())),
    },
    Builtin {
        name: "rational.cmp",
        params: &[Type::Rational, Type::Rational],
        result: Type::Int,
        description: "Exact ordered comparison without cross-product overflow.",
        run: |a| Ok(Value::Int(ordering_int(rat(a, 0)?.compare(rat(a, 1)?)?))),
    },
    Builtin {
        name: "rational.min",
        params: &[Type::Rational, Type::Rational],
        result: Type::Rational,
        description: "Smaller exact fraction.",
        run: |a| {
            let x = rat(a, 0)?;
            let y = rat(a, 1)?;
            rat_value(if x.compare(y)? == Ordering::Greater {
                y.clone()
            } else {
                x.clone()
            })
        },
    },
    Builtin {
        name: "rational.max",
        params: &[Type::Rational, Type::Rational],
        result: Type::Rational,
        description: "Larger exact fraction.",
        run: |a| {
            let x = rat(a, 0)?;
            let y = rat(a, 1)?;
            rat_value(if x.compare(y)? == Ordering::Less {
                y.clone()
            } else {
                x.clone()
            })
        },
    },
    Builtin {
        name: "complex.new",
        params: &[Type::Float, Type::Float],
        result: Type::Complex,
        description: "Finite real and imaginary components.",
        run: |a| Ok(Value::Complex(Complex::new(float(a, 0)?, float(a, 1)?)?)),
    },
    Builtin {
        name: "complex.from_real",
        params: &[Type::Float],
        result: Type::Complex,
        description: "Promote a finite real value explicitly.",
        run: |a| Ok(Value::Complex(Complex::new(float(a, 0)?, 0.0)?)),
    },
    Builtin {
        name: "complex.zero",
        params: &[],
        result: Type::Complex,
        description: "Return complex zero.",
        run: |_| Ok(Value::Complex(Complex::zero())),
    },
    Builtin {
        name: "complex.one",
        params: &[],
        result: Type::Complex,
        description: "Return complex one.",
        run: |_| Ok(Value::Complex(Complex::one())),
    },
    Builtin {
        name: "complex.i",
        params: &[],
        result: Type::Complex,
        description: "Return complex i.",
        run: |_| Ok(Value::Complex(Complex::new(0.0, 1.0)?)),
    },
    Builtin {
        name: "complex.real",
        params: &[Type::Complex],
        result: Type::Float,
        description: "Return complex real.",
        run: |a| finite(cx(a, 0)?.real()),
    },
    Builtin {
        name: "complex.imag",
        params: &[Type::Complex],
        result: Type::Float,
        description: "Return complex imag.",
        run: |a| finite(cx(a, 0)?.imag()),
    },
    Builtin {
        name: "complex.abs",
        params: &[Type::Complex],
        result: Type::Float,
        description: "Return complex abs.",
        run: |a| finite(cx(a, 0)?.abs()),
    },
    Builtin {
        name: "complex.arg",
        params: &[Type::Complex],
        result: Type::Float,
        description: "Principal argument in radians; zero is invalid.",
        run: |a| finite(cx(a, 0)?.arg()?),
    },
    Builtin {
        name: "complex.is_zero",
        params: &[Type::Complex],
        result: Type::Bool,
        description: "Test both components for zero.",
        run: |a| Ok(Value::Bool(cx(a, 0)?.is_zero())),
    },
    Builtin {
        name: "complex.conj",
        params: &[Type::Complex],
        result: Type::Complex,
        description: "Complex conj.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.conjugate())),
    },
    Builtin {
        name: "complex.neg",
        params: &[Type::Complex],
        result: Type::Complex,
        description: "Complex neg.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.negated())),
    },
    Builtin {
        name: "complex.add",
        params: &[Type::Complex, Type::Complex],
        result: Type::Complex,
        description: "Finite complex add.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.plus(cx(a, 1)?)?)),
    },
    Builtin {
        name: "complex.sub",
        params: &[Type::Complex, Type::Complex],
        result: Type::Complex,
        description: "Finite complex sub.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.minus(cx(a, 1)?)?)),
    },
    Builtin {
        name: "complex.mul",
        params: &[Type::Complex, Type::Complex],
        result: Type::Complex,
        description: "Finite complex mul.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.times(cx(a, 1)?)?)),
    },
    Builtin {
        name: "complex.div",
        params: &[Type::Complex, Type::Complex],
        result: Type::Complex,
        description: "Scaled complex division.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.over(cx(a, 1)?)?)),
    },
    Builtin {
        name: "complex.scale",
        params: &[Type::Complex, Type::Float],
        result: Type::Complex,
        description: "Multiply by a finite scalar.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.scale(float(a, 1)?)?)),
    },
    Builtin {
        name: "complex.reciprocal",
        params: &[Type::Complex],
        result: Type::Complex,
        description: "Multiplicative inverse.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.reciprocal()?)),
    },
    Builtin {
        name: "complex.polar",
        params: &[Type::Float, Type::Float],
        result: Type::Complex,
        description: "Convert nonnegative radius and radians.",
        run: |a| Ok(Value::Complex(Complex::polar(float(a, 0)?, float(a, 1)?)?)),
    },
    Builtin {
        name: "complex.exp",
        params: &[Type::Complex],
        result: Type::Complex,
        description: "Principal or analytic complex exp.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.exp()?)),
    },
    Builtin {
        name: "complex.log",
        params: &[Type::Complex],
        result: Type::Complex,
        description: "Principal or analytic complex log.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.log()?)),
    },
    Builtin {
        name: "complex.sqrt",
        params: &[Type::Complex],
        result: Type::Complex,
        description: "Principal or analytic complex sqrt.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.sqrt()?)),
    },
    Builtin {
        name: "complex.sin",
        params: &[Type::Complex],
        result: Type::Complex,
        description: "Principal or analytic complex sin.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.sin()?)),
    },
    Builtin {
        name: "complex.cos",
        params: &[Type::Complex],
        result: Type::Complex,
        description: "Principal or analytic complex cos.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.cos()?)),
    },
    Builtin {
        name: "complex.tan",
        params: &[Type::Complex],
        result: Type::Complex,
        description: "Principal or analytic complex tan.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.tan()?)),
    },
    Builtin {
        name: "complex.pow_int",
        params: &[Type::Complex, Type::Int],
        result: Type::Complex,
        description: "Integer power from -4096 to 4096.",
        run: |a| Ok(Value::Complex(cx(a, 0)?.pow_int(integer(a, 1)?)?)),
    },
    Builtin {
        name: "complex.to_vector",
        params: &[Type::Complex],
        result: Type::Floats,
        description: "Return [real, imaginary].",
        run: |a| {
            let z = cx(a, 0)?;
            vector(vec![z.real(), z.imag()])
        },
    },
    Builtin {
        name: "poly.normalize",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Canonical normalize polynomial coefficients.",
        run: |a| vector(polynomial::normalize(floats(a, 0)?)?),
    },
    Builtin {
        name: "poly.monic",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Canonical monic polynomial coefficients.",
        run: |a| vector(polynomial::monic(floats(a, 0)?)?),
    },
    Builtin {
        name: "poly.degree",
        params: &[Type::Floats],
        result: Type::Int,
        description: "Degree; zero polynomial has degree -1.",
        run: |a| Ok(Value::Int(polynomial::degree(floats(a, 0)?)?)),
    },
    Builtin {
        name: "poly.eval",
        params: &[Type::Floats, Type::Float],
        result: Type::Float,
        description: "Horner evaluation with ascending coefficients.",
        run: |a| finite(polynomial::eval(floats(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "poly.eval_many",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Evaluate at bounded sample points.",
        run: |a| vector(polynomial::eval_many(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "poly.add",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Polynomial add with finite coefficients.",
        run: |a| vector(polynomial::add(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "poly.sub",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Polynomial sub with finite coefficients.",
        run: |a| vector(polynomial::sub(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "poly.mul",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Polynomial mul with finite coefficients.",
        run: |a| vector(polynomial::mul(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "poly.scale",
        params: &[Type::Floats, Type::Float],
        result: Type::Floats,
        description: "Scale all coefficients.",
        run: |a| vector(polynomial::scale(floats(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "poly.derivative",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Analytic first derivative coefficients.",
        run: |a| vector(polynomial::derivative(floats(a, 0)?)?),
    },
    Builtin {
        name: "poly.integral",
        params: &[Type::Floats, Type::Float],
        result: Type::Floats,
        description: "Analytic antiderivative with supplied constant.",
        run: |a| vector(polynomial::integral(floats(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "poly.definite_integral",
        params: &[Type::Floats, Type::Float, Type::Float],
        result: Type::Float,
        description: "Evaluate antiderivative across limits.",
        run: |a| {
            finite(polynomial::definite_integral(
                floats(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "poly.quotient",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Polynomial long division quotient.",
        run: |a| vector(polynomial::div_rem(floats(a, 0)?, floats(a, 1)?)?.0),
    },
    Builtin {
        name: "poly.remainder",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Polynomial long division remainder.",
        run: |a| vector(polynomial::div_rem(floats(a, 0)?, floats(a, 1)?)?.1),
    },
    Builtin {
        name: "poly.compose",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Compose p(q(x)).",
        run: |a| vector(polynomial::compose(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "poly.shift",
        params: &[Type::Floats, Type::Float],
        result: Type::Floats,
        description: "Substitute x + shift.",
        run: |a| vector(polynomial::compose(floats(a, 0)?, &[float(a, 1)?, 1.0])?),
    },
    Builtin {
        name: "poly.pow",
        params: &[Type::Floats, Type::Int],
        result: Type::Floats,
        description: "Nonnegative polynomial power up to 255.",
        run: |a| {
            vector(polynomial::power(
                floats(a, 0)?,
                u32::try_from(integer(a, 1)?).map_err(|_| "invalid exponent")?,
            )?)
        },
    },
    Builtin {
        name: "poly.from_roots",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Construct a monic polynomial from real roots.",
        run: |a| vector(polynomial::from_roots(floats(a, 0)?)?),
    },
    Builtin {
        name: "poly.real_roots",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Distinct real roots of degree at most two.",
        run: |a| vector(polynomial::real_roots(floats(a, 0)?)?),
    },
    Builtin {
        name: "poly.interpolate",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Newton interpolation through up to 64 distinct nodes.",
        run: |a| vector(polynomial::interpolate(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "poly.bisect",
        params: &[Type::Floats, Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "Find a bracketed polynomial root at explicit x tolerance.",
        run: |a| {
            finite(polynomial::bisect(
                floats(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
                float(a, 3)?,
            )?)
        },
    },
    Builtin {
        name: "numeric.trapezoid",
        params: &[Type::Floats, Type::Floats],
        result: Type::Float,
        description: "Composite trapezoid on an increasing explicit grid.",
        run: |a| finite(sampled::trapezoid(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "numeric.cumulative_trapezoid",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Prefix trapezoid integrals including initial zero.",
        run: |a| vector(sampled::cumulative_trapezoid(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "numeric.simpson",
        params: &[Type::Floats, Type::Float],
        result: Type::Float,
        description: "Composite Simpson on an odd uniform sample grid.",
        run: |a| finite(sampled::simpson(floats(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "numeric.gradient",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Uneven-grid gradient with one-sided endpoints.",
        run: |a| vector(sampled::gradient(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "numeric.linear",
        params: &[Type::Floats, Type::Floats, Type::Float],
        result: Type::Float,
        description: "Piecewise linear interpolation without extrapolation.",
        run: |a| finite(sampled::linear(floats(a, 0)?, floats(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "numeric.resample",
        params: &[Type::Floats, Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Piecewise linear interpolation at bounded query points.",
        run: |a| {
            vector(sampled::resample(
                floats(a, 0)?,
                floats(a, 1)?,
                floats(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "numeric.central_difference",
        params: &[Type::Floats, Type::Float],
        result: Type::Floats,
        description: "Interior central first derivative at uniform step.",
        run: |a| vector(sampled::central_difference(floats(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "numeric.second_difference",
        params: &[Type::Floats, Type::Float],
        result: Type::Floats,
        description: "Interior central second derivative at uniform step.",
        run: |a| vector(sampled::second_difference(floats(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "special.log_gamma",
        params: &[Type::Float],
        result: Type::Float,
        description: "Natural log of Gamma for positive x.",
        run: |a| finite(special::log_gamma(float(a, 0)?)?),
    },
    Builtin {
        name: "special.gamma",
        params: &[Type::Float],
        result: Type::Float,
        description: "Gamma for positive x; overflow rejected.",
        run: |a| finite(special::gamma(float(a, 0)?)?),
    },
    Builtin {
        name: "special.log_beta",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Natural log of Euler beta.",
        run: |a| finite(special::log_beta(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "special.beta",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Euler beta for positive shapes.",
        run: |a| finite(special::beta(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "special.gamma_p",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Regularized lower incomplete gamma P(a,x).",
        run: |a| finite(special::gamma_p(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "special.gamma_q",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Regularized upper incomplete gamma Q(a,x).",
        run: |a| finite(special::gamma_q(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "special.beta_i",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "Regularized incomplete beta I_x(a,b).",
        run: |a| finite(special::beta_i(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "special.erf",
        params: &[Type::Float],
        result: Type::Float,
        description: "Error function.",
        run: |a| finite(special::erf(float(a, 0)?)?),
    },
    Builtin {
        name: "special.erfc",
        params: &[Type::Float],
        result: Type::Float,
        description: "Complementary error function evaluated without lower-tail subtraction.",
        run: |a| finite(special::erfc(float(a, 0)?)?),
    },
    Builtin {
        name: "special.expit",
        params: &[Type::Float],
        result: Type::Float,
        description: "Overflow-resistant logistic sigmoid.",
        run: |a| finite(special::expit(float(a, 0)?)?),
    },
    Builtin {
        name: "special.logit",
        params: &[Type::Float],
        result: Type::Float,
        description: "Log odds for 0 < p < 1.",
        run: |a| finite(special::logit(float(a, 0)?)?),
    },
    Builtin {
        name: "special.softplus",
        params: &[Type::Float],
        result: Type::Float,
        description: "Stable log(1+exp(x)).",
        run: |a| finite(special::softplus(float(a, 0)?)?),
    },
    Builtin {
        name: "special.logaddexp",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "Stable log(exp(a)+exp(b)).",
        run: |a| finite(special::logaddexp(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "special.sinc",
        params: &[Type::Float],
        result: Type::Float,
        description: "Normalized sinc sin(pi*x)/(pi*x).",
        run: |a| finite(special::sinc(float(a, 0)?)?),
    },
    Builtin {
        name: "dist.normal_pdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "normal probability density.",
        run: |a| finite(dist::normal_pdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.normal_cdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "normal lower-tail cumulative probability.",
        run: |a| finite(dist::normal_cdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.normal_sf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "normal upper-tail survival probability.",
        run: |a| finite(dist::normal_sf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.normal_quantile",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "normal quantile at a probability.",
        run: |a| {
            finite(dist::normal_quantile(
                float(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "dist.uniform_pdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "uniform probability density.",
        run: |a| finite(dist::uniform_pdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.uniform_cdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "uniform lower-tail cumulative probability.",
        run: |a| finite(dist::uniform_cdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.uniform_quantile",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "uniform quantile at a probability.",
        run: |a| {
            finite(dist::uniform_quantile(
                float(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "dist.exponential_pdf",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "exponential probability density.",
        run: |a| finite(dist::exponential_pdf(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "dist.exponential_cdf",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "exponential lower-tail cumulative probability.",
        run: |a| finite(dist::exponential_cdf(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "dist.exponential_quantile",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "exponential quantile at a probability.",
        run: |a| finite(dist::exponential_quantile(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "dist.logistic_pdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "logistic probability density.",
        run: |a| {
            finite(dist::logistic_pdf(
                float(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "dist.logistic_cdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "logistic lower-tail cumulative probability.",
        run: |a| {
            finite(dist::logistic_cdf(
                float(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "dist.logistic_quantile",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "logistic quantile at a probability.",
        run: |a| {
            finite(dist::logistic_quantile(
                float(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "dist.laplace_pdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "laplace probability density.",
        run: |a| finite(dist::laplace_pdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.laplace_cdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "laplace lower-tail cumulative probability.",
        run: |a| finite(dist::laplace_cdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.laplace_quantile",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "laplace quantile at a probability.",
        run: |a| {
            finite(dist::laplace_quantile(
                float(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "dist.weibull_pdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "weibull probability density.",
        run: |a| finite(dist::weibull_pdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.weibull_cdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "weibull lower-tail cumulative probability.",
        run: |a| finite(dist::weibull_cdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.weibull_quantile",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "weibull quantile at a probability.",
        run: |a| {
            finite(dist::weibull_quantile(
                float(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "dist.lognormal_pdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "lognormal probability density.",
        run: |a| {
            finite(dist::lognormal_pdf(
                float(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "dist.lognormal_cdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "lognormal lower-tail cumulative probability.",
        run: |a| {
            finite(dist::lognormal_cdf(
                float(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "dist.lognormal_quantile",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "lognormal quantile at a probability.",
        run: |a| {
            finite(dist::lognormal_quantile(
                float(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "dist.gamma_pdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "gamma probability density.",
        run: |a| finite(dist::gamma_pdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.gamma_cdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "gamma lower-tail cumulative probability.",
        run: |a| finite(dist::gamma_cdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.gamma_sf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "gamma upper-tail survival probability.",
        run: |a| finite(dist::gamma_sf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.beta_pdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "beta probability density.",
        run: |a| finite(dist::beta_pdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.beta_cdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "beta lower-tail cumulative probability.",
        run: |a| finite(dist::beta_cdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.chi_square_pdf",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "chi_square probability density.",
        run: |a| finite(dist::chi_square_pdf(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "dist.chi_square_cdf",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "chi_square lower-tail cumulative probability.",
        run: |a| finite(dist::chi_square_cdf(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "dist.chi_square_sf",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "chi_square upper-tail survival probability.",
        run: |a| finite(dist::chi_square_sf(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "dist.student_t_pdf",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "student_t probability density.",
        run: |a| finite(dist::student_t_pdf(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "dist.student_t_cdf",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "student_t lower-tail cumulative probability.",
        run: |a| finite(dist::student_t_cdf(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "dist.student_t_sf",
        params: &[Type::Float, Type::Float],
        result: Type::Float,
        description: "student_t upper-tail survival probability.",
        run: |a| finite(dist::student_t_sf(float(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "dist.f_pdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "f probability density.",
        run: |a| finite(dist::f_pdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.f_cdf",
        params: &[Type::Float, Type::Float, Type::Float],
        result: Type::Float,
        description: "f lower-tail cumulative probability.",
        run: |a| finite(dist::f_cdf(float(a, 0)?, float(a, 1)?, float(a, 2)?)?),
    },
    Builtin {
        name: "dist.binomial_pmf",
        params: &[Type::Int, Type::Int, Type::Float],
        result: Type::Float,
        description: "Binomial P(X=k); n <= 4096.",
        run: |a| {
            finite(dist::binomial_pmf(
                integer(a, 0)?,
                integer(a, 1)?,
                float(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "dist.binomial_cdf",
        params: &[Type::Int, Type::Int, Type::Float],
        result: Type::Float,
        description: "Binomial P(X<=k); n <= 4096.",
        run: |a| {
            finite(dist::binomial_cdf(
                integer(a, 0)?,
                integer(a, 1)?,
                float(a, 2)?,
            )?)
        },
    },
    Builtin {
        name: "dist.poisson_pmf",
        params: &[Type::Int, Type::Float],
        result: Type::Float,
        description: "Poisson P(X=k), rate 0..4096.",
        run: |a| finite(dist::poisson_pmf(integer(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "dist.poisson_cdf",
        params: &[Type::Int, Type::Float],
        result: Type::Float,
        description: "Poisson P(X<=k), k <= 4096 and rate 0..4096.",
        run: |a| finite(dist::poisson_cdf(integer(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "dist.geometric_pmf",
        params: &[Type::Int, Type::Float],
        result: Type::Float,
        description: "Geometric trial count P(X=k), starting at one.",
        run: |a| finite(dist::geometric_pmf(integer(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "dist.geometric_cdf",
        params: &[Type::Int, Type::Float],
        result: Type::Float,
        description: "Geometric trial count P(X<=k).",
        run: |a| finite(dist::geometric_cdf(integer(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "signal.fft",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Radix-2 real FFT; interleaved real/imaginary output.",
        run: |a| vector(signal::fft(floats(a, 0)?)?),
    },
    Builtin {
        name: "signal.fft_complex",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Radix-2 complex FFT on interleaved pairs.",
        run: |a| vector(signal::fft_complex(floats(a, 0)?)?),
    },
    Builtin {
        name: "signal.ifft",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Inverse complex FFT with 1/N normalization.",
        run: |a| vector(signal::ifft(floats(a, 0)?)?),
    },
    Builtin {
        name: "signal.magnitude",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Magnitude of interleaved complex bins.",
        run: |a| vector(signal::magnitude(floats(a, 0)?)?),
    },
    Builtin {
        name: "signal.phase",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Phase in radians of interleaved complex bins.",
        run: |a| vector(signal::phase(floats(a, 0)?)?),
    },
    Builtin {
        name: "signal.power",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Unnormalized magnitude squared per complex bin.",
        run: |a| vector(signal::power(floats(a, 0)?)?),
    },
    Builtin {
        name: "signal.convolve",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Full linear convolution; bounded product of lengths.",
        run: |a| vector(signal::convolve(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "signal.correlate",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Full real cross-correlation ordered by increasing lag.",
        run: |a| vector(signal::correlate(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "signal.moving_average",
        params: &[Type::Floats, Type::Int],
        result: Type::Floats,
        description: "Valid sliding arithmetic average.",
        run: |a| {
            vector(signal::moving_average(
                floats(a, 0)?,
                index(integer(a, 1)?)?,
            )?)
        },
    },
    Builtin {
        name: "signal.ema",
        params: &[Type::Floats, Type::Float],
        result: Type::Floats,
        description: "Exponential moving average initialized at first sample.",
        run: |a| vector(signal::ema(floats(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "signal.hann",
        params: &[Type::Int],
        result: Type::Floats,
        description: "Symmetric Hann window; length 1 returns [1].",
        run: |a| vector(signal::hann(index(integer(a, 0)?)?)?),
    },
    Builtin {
        name: "signal.hamming",
        params: &[Type::Int],
        result: Type::Floats,
        description: "Symmetric Hamming window; length 1 returns [1].",
        run: |a| vector(signal::hamming(index(integer(a, 0)?)?)?),
    },
    Builtin {
        name: "signal.blackman",
        params: &[Type::Int],
        result: Type::Floats,
        description: "Symmetric Blackman window; length 1 returns [1].",
        run: |a| vector(signal::blackman(index(integer(a, 0)?)?)?),
    },
    Builtin {
        name: "signal.autocorrelate",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Full unnormalized real autocorrelation.",
        run: |a| vector(signal::autocorrelate(floats(a, 0)?)?),
    },
    Builtin {
        name: "robust.mad",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Median absolute deviation, unscaled.",
        run: |a| finite(robust::mad(floats(a, 0)?)?),
    },
    Builtin {
        name: "robust.iqr",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Interquartile range using linear interpolation.",
        run: |a| finite(robust::iqr(floats(a, 0)?)?),
    },
    Builtin {
        name: "robust.trimmed_mean",
        params: &[Type::Floats, Type::Float],
        result: Type::Float,
        description: "Mean after removing floor(n*fraction) values per tail.",
        run: |a| finite(robust::trimmed_mean(floats(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "robust.winsorized_mean",
        params: &[Type::Floats, Type::Float],
        result: Type::Float,
        description: "Mean after replacing clipped tails by retained boundaries.",
        run: |a| finite(robust::winsorized_mean(floats(a, 0)?, float(a, 1)?)?),
    },
    Builtin {
        name: "robust.skewness",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Population standardized third central moment.",
        run: |a| finite(robust::skewness(floats(a, 0)?)?),
    },
    Builtin {
        name: "robust.excess_kurtosis",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Population excess kurtosis (normal = 0).",
        run: |a| finite(robust::excess_kurtosis(floats(a, 0)?)?),
    },
    Builtin {
        name: "robust.rank",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "One-based average ranks for ties.",
        run: |a| vector(robust::rank(floats(a, 0)?)?),
    },
    Builtin {
        name: "robust.spearman",
        params: &[Type::Floats, Type::Floats],
        result: Type::Float,
        description: "Pearson correlation of average ranks.",
        run: |a| finite(robust::spearman(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "robust.entropy",
        params: &[Type::Floats],
        result: Type::Float,
        description: "Shannon entropy in nats; normalizes nonnegative weights.",
        run: |a| finite(robust::entropy(floats(a, 0)?)?),
    },
    Builtin {
        name: "robust.histogram",
        params: &[Type::Floats, Type::Int, Type::Float, Type::Float],
        result: Type::Floats,
        description: "Equal-width counts; last bin includes right endpoint, outside ignored.",
        run: |a| {
            vector(robust::histogram(
                floats(a, 0)?,
                index(integer(a, 1)?)?,
                float(a, 2)?,
                float(a, 3)?,
            )?)
        },
    },
    Builtin {
        name: "robust.linear_fit",
        params: &[Type::Floats, Type::Floats],
        result: Type::Floats,
        description: "Simple least squares [intercept,slope].",
        run: |a| vector(robust::linear_fit(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "robust.linear_r2",
        params: &[Type::Floats, Type::Floats],
        result: Type::Float,
        description: "Coefficient of determination for simple regression.",
        run: |a| finite(robust::linear_r2(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "robust.rmse",
        params: &[Type::Floats, Type::Floats],
        result: Type::Float,
        description: "Root mean squared error.",
        run: |a| finite(robust::rmse(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "robust.mae",
        params: &[Type::Floats, Type::Floats],
        result: Type::Float,
        description: "Mean absolute error.",
        run: |a| finite(robust::mae(floats(a, 0)?, floats(a, 1)?)?),
    },
    Builtin {
        name: "robust.zscore",
        params: &[Type::Floats],
        result: Type::Floats,
        description: "Population z scores; constant vectors rejected.",
        run: |a| vector(robust::zscore(floats(a, 0)?)?),
    },
    Builtin {
        name: "ode.euler_poly",
        params: &[Type::Floats, Type::Float, Type::Float, Type::Int],
        result: Type::Floats,
        description: "Euler trajectory for y prime = polynomial(y), including initial value.",
        run: |a| {
            vector(ode::euler_poly(
                floats(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
                index(integer(a, 3)?)?,
            )?)
        },
    },
    Builtin {
        name: "ode.rk4_poly",
        params: &[Type::Floats, Type::Float, Type::Float, Type::Int],
        result: Type::Floats,
        description: "Fixed-step RK4 trajectory for autonomous polynomial ODE.",
        run: |a| {
            vector(ode::rk4_poly(
                floats(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
                index(integer(a, 3)?)?,
            )?)
        },
    },
    Builtin {
        name: "ode.rk4_harmonic",
        params: &[
            Type::Float,
            Type::Float,
            Type::Float,
            Type::Float,
            Type::Int,
        ],
        result: Type::Floats,
        description: "RK4 harmonic oscillator y double-prime=-omega squared*y; interleaved y,v.",
        run: |a| {
            vector(ode::rk4_harmonic(
                float(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
                float(a, 3)?,
                index(integer(a, 4)?)?,
            )?)
        },
    },
    Builtin {
        name: "ode.solve",
        params: &[
            Type::String,
            Type::Floats,
            Type::Float,
            Type::Float,
            Type::Int,
            Type::String,
        ],
        result: Type::Floats,
        description:
            "General coupled ODE system, fixed Euler/midpoint/Heun/RK4, time-major state output.",
        run: |a| {
            vector(ivp::fixed(
                text(a, 0)?,
                floats(a, 1)?,
                float(a, 2)?,
                float(a, 3)?,
                index(integer(a, 4)?)?,
                text(a, 5)?,
            )?)
        },
    },
    Builtin {
        name: "ode.adaptive",
        params: &[
            Type::String,
            Type::Floats,
            Type::Float,
            Type::Float,
            Type::Int,
            Type::Floats,
        ],
        result: Type::Floats,
        description: "General adaptive RK4 step-doubling with absolute/relative tolerance.",
        run: |a| {
            vector(ivp::adaptive(
                text(a, 0)?,
                floats(a, 1)?,
                float(a, 2)?,
                float(a, 3)?,
                index(integer(a, 4)?)?,
                floats(a, 5)?,
                false,
            )?)
        },
    },
    Builtin {
        name: "ode.stiff",
        params: &[
            Type::String,
            Type::Floats,
            Type::Float,
            Type::Float,
            Type::Int,
            Type::Floats,
        ],
        result: Type::Floats,
        description: "Adaptive implicit Euler/Newton integration for stiff systems.",
        run: |a| {
            vector(ivp::adaptive(
                text(a, 0)?,
                floats(a, 1)?,
                float(a, 2)?,
                float(a, 3)?,
                index(integer(a, 4)?)?,
                floats(a, 5)?,
                true,
            )?)
        },
    },
    Builtin {
        name: "ode.linear_bvp",
        params: &[Type::Floats, Type::Floats, Type::Floats, Type::Int],
        result: Type::Floats,
        description:
            "Constant-coefficient second-order linear Dirichlet BVP via central differences.",
        run: |a| {
            vector(ivp::linear_bvp(
                floats(a, 0)?,
                floats(a, 1)?,
                floats(a, 2)?,
                index(integer(a, 3)?)?,
            )?)
        },
    },
    Builtin {
        name: "ode.heat",
        params: &[Type::Floats, Type::Float, Type::Float, Type::Int],
        result: Type::Floats,
        description:
            "One-dimensional heat equation with fixed boundaries and stable explicit stencil.",
        run: |a| {
            vector(ivp::heat(
                floats(a, 0)?,
                float(a, 1)?,
                float(a, 2)?,
                index(integer(a, 3)?)?,
            )?)
        },
    },
    Builtin {
        name: "ode.shoot",
        params: &[
            Type::String,
            Type::Floats,
            Type::Floats,
            Type::Floats,
            Type::Int,
            Type::Float,
        ],
        result: Type::Floats,
        description: "Two-state nonlinear Dirichlet BVP via bracketed RK4 shooting.",
        run: |a| {
            vector(ivp::shooting(
                text(a, 0)?,
                floats(a, 1)?,
                floats(a, 2)?,
                floats(a, 3)?,
                index(integer(a, 4)?)?,
                float(a, 5)?,
            )?)
        },
    },
    Builtin {
        name: "ode.wave",
        params: &[
            Type::Floats,
            Type::Floats,
            Type::Float,
            Type::Float,
            Type::Int,
        ],
        result: Type::Floats,
        description: "One-dimensional centered wave stencil with fixed endpoints.",
        run: |a| {
            vector(ivp::wave(
                floats(a, 0)?,
                floats(a, 1)?,
                float(a, 2)?,
                float(a, 3)?,
                index(integer(a, 4)?)?,
            )?)
        },
    },
    Builtin {
        name: "ode.heat2d",
        params: &[Type::Floats, Type::Int, Type::Float, Type::Float, Type::Int],
        result: Type::Floats,
        description: "Two-dimensional rectangular heat stencil with fixed perimeter.",
        run: |a| {
            vector(ivp::heat2d(
                floats(a, 0)?,
                index(integer(a, 1)?)?,
                float(a, 2)?,
                float(a, 3)?,
                index(integer(a, 4)?)?,
            )?)
        },
    },
    Builtin {
        name: "web.html_escape",
        params: &[Type::String],
        result: Type::String,
        description: "Escape text for HTML text and quoted attributes.",
        run: |a| string(crate::web::escape_html(text(a, 0)?)?),
    },
    Builtin {
        name: "web.json_quote",
        params: &[Type::String],
        result: Type::String,
        description: "Encode a complete JSON string literal (not HTML or script source).",
        run: |a| string(crate::web::json_quote(text(a, 0)?)?),
    },
    Builtin {
        name: "web.url_encode",
        params: &[Type::String],
        result: Type::String,
        description: "Percent-encode one UTF-8 URL component.",
        run: |a| string(crate::web::url_encode(text(a, 0)?)?),
    },
    Builtin {
        name: "ui.element",
        params: &[Type::String, Type::String, Type::String],
        result: Type::String,
        description: "Allowlisted HTML text element with escaped content and class tokens.",
        run: |a| string(crate::web::element(text(a, 0)?, text(a, 1)?, text(a, 2)?)?),
    },
    Builtin {
        name: "ui.group",
        params: &[Type::String, Type::String, Type::String],
        result: Type::String,
        description: "Allowlisted HTML container wrapping trusted markup, not user input.",
        run: |a| string(crate::web::group(text(a, 0)?, text(a, 1)?, text(a, 2)?)?),
    },
    Builtin {
        name: "ui.document",
        params: &[Type::String, Type::String, Type::Bool],
        result: Type::String,
        description: "HTML document with local CSS and optional trusted local script; CSP meta.",
        run: |a| {
            string(crate::web::document(
                text(a, 0)?,
                text(a, 1)?,
                boolean(a, 2)?,
            )?)
        },
    },
];
