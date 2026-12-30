//! Bounded finite binary64 polynomials; coefficients are ascending in degree.
//! Operations normalize exact trailing zeros, never silently prune small terms.
use super::NumericResult;

pub const MAX_COEFFICIENTS: usize = 256;
fn finite(x: f64) -> NumericResult<f64> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err("non-finite polynomial result".into())
    }
}
pub fn normalize(values: &[f64]) -> NumericResult<Vec<f64>> {
    if values.is_empty() || values.len() > MAX_COEFFICIENTS || values.iter().any(|x| !x.is_finite())
    {
        return Err("polynomial requires 1..256 finite coefficients".into());
    }
    let mut result = values.to_vec();
    while result.len() > 1 && result.last() == Some(&0.0) {
        result.pop();
    }
    if result.len() == 1 && result[0] == 0.0 {
        result[0] = 0.0;
    }
    Ok(result)
}
pub fn degree(values: &[f64]) -> NumericResult<i64> {
    let p = normalize(values)?;
    Ok(if p == [0.0] { -1 } else { p.len() as i64 - 1 })
}
pub fn eval(values: &[f64], x: f64) -> NumericResult<f64> {
    let p = normalize(values)?;
    if !x.is_finite() {
        return Err("non-finite evaluation input".into());
    }
    p.iter()
        .rev()
        .try_fold(0.0_f64, |a, &b| finite(a.mul_add(x, b)))
}
pub fn eval_many(values: &[f64], points: &[f64]) -> NumericResult<Vec<f64>> {
    normalize(values)?;
    if points.len() > 4096 {
        return Err("evaluation point limit exceeded".into());
    }
    points.iter().map(|&x| eval(values, x)).collect()
}
fn zip(a: &[f64], b: &[f64], sign: f64) -> NumericResult<Vec<f64>> {
    let a = normalize(a)?;
    let b = normalize(b)?;
    let result = (0..a.len().max(b.len()))
        .map(|i| finite(a.get(i).copied().unwrap_or(0.0) + sign * b.get(i).copied().unwrap_or(0.0)))
        .collect::<NumericResult<Vec<_>>>()?;
    normalize(&result)
}
pub fn add(a: &[f64], b: &[f64]) -> NumericResult<Vec<f64>> {
    zip(a, b, 1.0)
}
pub fn sub(a: &[f64], b: &[f64]) -> NumericResult<Vec<f64>> {
    zip(a, b, -1.0)
}
pub fn scale(a: &[f64], factor: f64) -> NumericResult<Vec<f64>> {
    let result = normalize(a)?
        .iter()
        .map(|&v| finite(v * factor))
        .collect::<NumericResult<Vec<_>>>()?;
    normalize(&result)
}
pub fn mul(a: &[f64], b: &[f64]) -> NumericResult<Vec<f64>> {
    let a = normalize(a)?;
    let b = normalize(b)?;
    if a == [0.0] || b == [0.0] {
        return Ok(vec![0.0]);
    }
    let len = a.len() + b.len() - 1;
    if len > MAX_COEFFICIENTS {
        return Err("polynomial degree limit exceeded".into());
    }
    let mut result = vec![0.0; len];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            result[i + j] = finite(x.mul_add(y, result[i + j]))?;
        }
    }
    normalize(&result)
}
pub fn derivative(a: &[f64]) -> NumericResult<Vec<f64>> {
    let p = normalize(a)?;
    if p.len() == 1 {
        return Ok(vec![0.0]);
    }
    normalize(
        &p.iter()
            .enumerate()
            .skip(1)
            .map(|(i, &x)| finite(x * i as f64))
            .collect::<NumericResult<Vec<_>>>()?,
    )
}
pub fn integral(a: &[f64], constant: f64) -> NumericResult<Vec<f64>> {
    let p = normalize(a)?;
    if p == [0.0] {
        return normalize(&[constant]);
    }
    if p.len() >= MAX_COEFFICIENTS {
        return Err("polynomial degree limit exceeded".into());
    }
    let mut result = vec![finite(constant)?];
    for (i, &x) in p.iter().enumerate() {
        result.push(finite(x / (i + 1) as f64)?);
    }
    normalize(&result)
}
pub fn definite_integral(a: &[f64], lo: f64, hi: f64) -> NumericResult<f64> {
    let p = integral(a, 0.0)?;
    finite(eval(&p, hi)? - eval(&p, lo)?)
}
pub fn div_rem(a: &[f64], b: &[f64]) -> NumericResult<(Vec<f64>, Vec<f64>)> {
    let mut r = normalize(a)?;
    let b = normalize(b)?;
    if b == [0.0] {
        return Err("zero polynomial divisor".into());
    }
    if r.len() < b.len() {
        return Ok((vec![0.0], r));
    }
    let mut q = vec![0.0; r.len() - b.len() + 1];
    for k in (0..q.len()).rev() {
        let factor = finite(r[k + b.len() - 1] / b[b.len() - 1])?;
        q[k] = factor;
        for (j, &coeff) in b.iter().enumerate().take(b.len() - 1) {
            r[k + j] = finite((-factor).mul_add(coeff, r[k + j]))?;
        }
        // By definition this leading term was eliminated; residual is
        // represented in lower coefficients, not a spurious leading degree.
        r[k + b.len() - 1] = 0.0;
    }
    Ok((normalize(&q)?, normalize(&r)?))
}
pub fn compose(a: &[f64], b: &[f64]) -> NumericResult<Vec<f64>> {
    let a = normalize(a)?;
    let b = normalize(b)?;
    let mut acc = vec![0.0];
    for &c in a.iter().rev() {
        acc = add(&mul(&acc, &b)?, &[c])?;
    }
    Ok(acc)
}
pub fn power(a: &[f64], mut exponent: u32) -> NumericResult<Vec<f64>> {
    if exponent > 255 {
        return Err("polynomial exponent limit exceeded".into());
    }
    let mut acc = vec![1.0];
    let mut base = normalize(a)?;
    while exponent > 0 {
        if exponent & 1 != 0 {
            acc = mul(&acc, &base)?;
        }
        exponent >>= 1;
        if exponent > 0 {
            base = mul(&base, &base)?;
        }
    }
    Ok(acc)
}
pub fn from_roots(roots: &[f64]) -> NumericResult<Vec<f64>> {
    if roots.len() >= MAX_COEFFICIENTS {
        return Err("polynomial root count limit exceeded".into());
    }
    let mut acc = vec![1.0];
    for &r in roots {
        acc = mul(&acc, &[-r, 1.0])?;
    }
    Ok(acc)
}
pub fn monic(values: &[f64]) -> NumericResult<Vec<f64>> {
    let p = normalize(values)?;
    if p == [0.0] {
        return Err("zero polynomial is not monic".into());
    }
    let leading = p[p.len() - 1];
    normalize(
        &p.iter()
            .map(|&x| finite(x / leading))
            .collect::<NumericResult<Vec<_>>>()?,
    )
}
pub fn real_roots(values: &[f64]) -> NumericResult<Vec<f64>> {
    let p = normalize(values)?;
    match p.as_slice() {
        [c] if *c != 0.0 => Ok(vec![]),
        [_] => Err("zero polynomial has infinitely many roots".into()),
        [c, b] => Ok(vec![finite(-c / b)?]),
        [c, b, a] => {
            let scale = a.abs().max(b.abs()).max(c.abs());
            let (a, b, c) = (a / scale, b / scale, c / scale);
            if a == 0.0 {
                return Err("quadratic coefficients exceed stable dynamic range".into());
            }
            let disc = finite(b * b - 4.0 * a * c)?;
            if disc < 0.0 {
                return Ok(vec![]);
            }
            if disc == 0.0 {
                return Ok(vec![finite(-b / (2.0 * a))?]);
            }
            let q = -0.5 * (b + disc.sqrt().copysign(b));
            if q == 0.0 {
                return Err("quadratic root precision limit".into());
            }
            let mut roots = vec![finite(q / a)?, finite(c / q)?];
            roots.sort_by(f64::total_cmp);
            Ok(roots)
        }
        _ => Err("real_roots supports degree at most two".into()),
    }
}
pub fn interpolate(xs: &[f64], ys: &[f64]) -> NumericResult<Vec<f64>> {
    if xs.len() != ys.len()
        || xs.is_empty()
        || xs.len() > 64
        || xs.iter().chain(ys).any(|v| !v.is_finite())
    {
        return Err("interpolation requires equal finite arrays of 1..64 points".into());
    }
    // Newton divided differences followed by conversion to monomial basis.
    let mut coefficients = ys.to_vec();
    for order in 1..xs.len() {
        for i in (order..xs.len()).rev() {
            let delta = finite(xs[i] - xs[i - order])?;
            if delta == 0.0 {
                return Err("duplicate interpolation nodes".into());
            }
            coefficients[i] = finite((coefficients[i] - coefficients[i - 1]) / delta)?;
        }
    }
    let mut p = vec![coefficients[xs.len() - 1]];
    for i in (0..xs.len() - 1).rev() {
        p = add(&mul(&p, &[-xs[i], 1.0])?, &[coefficients[i]])?;
    }
    Ok(p)
}
/// Bracketed polynomial root, explicit absolute x tolerance and bounded work.
pub fn bisect(values: &[f64], mut lo: f64, mut hi: f64, tolerance: f64) -> NumericResult<f64> {
    let p = normalize(values)?;
    if !lo.is_finite() || !hi.is_finite() || lo >= hi || !tolerance.is_finite() || tolerance <= 0.0
    {
        return Err("invalid bisection interval or tolerance".into());
    }
    let mut f_lo = eval(&p, lo)?;
    let f_hi = eval(&p, hi)?;
    if f_lo == 0.0 {
        return Ok(lo);
    }
    if f_hi == 0.0 {
        return Ok(hi);
    }
    if f_lo.is_sign_negative() == f_hi.is_sign_negative() {
        return Err("root is not bracketed".into());
    }
    for _ in 0..256 {
        let mid = lo * 0.5 + hi * 0.5;
        let value = eval(&p, mid)?;
        if value == 0.0 || (hi * 0.5 - lo * 0.5) < tolerance * 0.5 {
            return Ok(mid);
        }
        if mid == lo || mid == hi {
            return Err("bisection precision limit".into());
        }
        if f_lo.is_sign_negative() == value.is_sign_negative() {
            lo = mid;
            f_lo = value;
        } else {
            hi = mid;
        }
    }
    Err("bisection did not converge within 256 iterations".into())
}
