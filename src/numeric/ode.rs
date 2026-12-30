//! Fixed-step initial-value solvers for explicit bounded problem families.
use super::{polynomial, special::finite, NumericResult};
fn steps(y: f64, h: f64, n: usize, max: usize) -> NumericResult<()> {
    finite(y)?;
    finite(h)?;
    if h == 0.0 || n > max {
        return Err("nonzero finite step and bounded step count required".into());
    }
    Ok(())
}
fn solve_poly(
    coefficients: &[f64],
    initial: f64,
    h: f64,
    n: usize,
    rk4: bool,
) -> NumericResult<Vec<f64>> {
    steps(initial, h, n, 4095)?;
    let c = polynomial::normalize(coefficients)?;
    if c.len() > 32 {
        return Err("ODE polynomial supports at most 32 coefficients".into());
    }
    let eval = |y: f64| c.iter().rev().try_fold(0.0, |acc, &v| finite(acc * y + v));
    let mut y = initial;
    let mut out = Vec::with_capacity(n + 1);
    out.push(y);
    for _ in 0..n {
        let k1 = finite(h * eval(y)?)?;
        y = if rk4 {
            let k2 = finite(h * eval(finite(y + k1 * 0.5)?)?)?;
            let k3 = finite(h * eval(finite(y + k2 * 0.5)?)?)?;
            let k4 = finite(h * eval(finite(y + k3)?)?)?;
            finite(y + k1 / 6.0 + k2 / 3.0 + k3 / 3.0 + k4 / 6.0)?
        } else {
            finite(y + k1)?
        };
        out.push(y);
    }
    Ok(out)
}
pub fn euler_poly(c: &[f64], y: f64, h: f64, n: usize) -> NumericResult<Vec<f64>> {
    solve_poly(c, y, h, n, false)
}
pub fn rk4_poly(c: &[f64], y: f64, h: f64, n: usize) -> NumericResult<Vec<f64>> {
    solve_poly(c, y, h, n, true)
}
pub fn rk4_harmonic(
    mut y: f64,
    mut v: f64,
    omega: f64,
    h: f64,
    n: usize,
) -> NumericResult<Vec<f64>> {
    steps(y, h, n, 2047)?;
    finite(v)?;
    finite(omega)?;
    if omega < 0.0 {
        return Err("frequency must be nonnegative".into());
    }
    let w2 = finite(omega * omega)?;
    let mut out = Vec::with_capacity(2 * (n + 1));
    out.extend([y, v]);
    let f = |y: f64, v: f64| -> NumericResult<(f64, f64)> {
        Ok((finite(h * v)?, finite(-w2 * y * h)?))
    };
    for _ in 0..n {
        let (a, b) = f(y, v)?;
        let (c, d) = f(finite(y + a * 0.5)?, finite(v + b * 0.5)?)?;
        let (e, g) = f(finite(y + c * 0.5)?, finite(v + d * 0.5)?)?;
        let (i, j) = f(finite(y + e)?, finite(v + g)?)?;
        y = finite(y + a / 6.0 + c / 3.0 + e / 3.0 + i / 6.0)?;
        v = finite(v + b / 6.0 + d / 3.0 + g / 3.0 + j / 6.0)?;
        out.extend([y, v]);
    }
    Ok(out)
}
