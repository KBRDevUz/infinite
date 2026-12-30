//! Bounded real special functions. All results are binary64 approximations.
use super::NumericResult;
use std::f64::consts::PI;

const EPS: f64 = 4.0e-15;
const TINY: f64 = 1.0e-300;
const ITERATIONS: usize = 10_000;

pub(super) fn finite(x: f64) -> NumericResult<f64> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err("non-finite numerical result".into())
    }
}
pub(super) fn positive(x: f64) -> NumericResult<()> {
    if x.is_finite() && x > 0.0 {
        Ok(())
    } else {
        Err("positive finite parameter required".into())
    }
}
pub(super) fn shape(x: f64) -> NumericResult<()> {
    if (1.0e-6..=10_000.0).contains(&x) {
        Ok(())
    } else {
        Err("shape must be in 1e-6..10000".into())
    }
}
pub(super) fn probability(x: f64) -> NumericResult<()> {
    if (0.0..=1.0).contains(&x) {
        Ok(())
    } else {
        Err("probability must be in [0,1]".into())
    }
}
pub(super) fn open_probability(x: f64) -> NumericResult<()> {
    if x > 0.0 && x < 1.0 {
        Ok(())
    } else {
        Err("probability must be strictly between zero and one".into())
    }
}
pub(super) fn bounded_probability(x: f64) -> NumericResult<f64> {
    finite(x)?;
    if !(-1.0e-9..=1.0 + 1.0e-9).contains(&x) {
        return Err("probability calculation lost precision".into());
    }
    Ok(x.clamp(0.0, 1.0))
}

// Lanczos approximation, g=7, positive real argument. Reflection handles small x.
pub fn log_gamma(x: f64) -> NumericResult<f64> {
    if !(1.0e-6..=1_000_000.0).contains(&x) {
        return Err("gamma argument must be in 1e-6..1000000".into());
    }
    if x == 1.0 || x == 2.0 {
        return Ok(0.0);
    }
    if x < 0.5 {
        return finite(PI.ln() - (PI * x).sin().ln() - log_gamma(1.0 - x)?);
    }
    const C: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    let z = x - 1.0;
    let mut sum = C[0];
    for (i, c) in C.iter().enumerate().skip(1) {
        sum += c / (z + i as f64);
    }
    let t = z + 7.5;
    finite(0.5 * (2.0 * PI).ln() + (z + 0.5) * t.ln() - t + sum.ln())
}
pub fn gamma(x: f64) -> NumericResult<f64> {
    finite(log_gamma(x)?.exp())
}
pub fn log_beta(a: f64, b: f64) -> NumericResult<f64> {
    shape(a)?;
    shape(b)?;
    finite(log_gamma(a)? + log_gamma(b)? - log_gamma(a + b)?)
}
pub fn beta(a: f64, b: f64) -> NumericResult<f64> {
    finite(log_beta(a, b)?.exp())
}
fn nonzero(x: f64) -> f64 {
    if x.abs() < TINY {
        TINY.copysign(x)
    } else {
        x
    }
}

fn gamma_pair(a: f64, x: f64) -> NumericResult<(f64, f64)> {
    shape(a)?;
    if !x.is_finite() || x < 0.0 {
        return Err("gamma x must be finite and nonnegative".into());
    }
    if x == 0.0 {
        return Ok((0.0, 1.0));
    }
    if x >= 1.0e8 {
        return Ok((1.0, 0.0));
    }
    let log_scale = a * x.ln() - x - log_gamma(a)?;
    if x < a + 1.0 {
        let mut term = 1.0 / a;
        let mut sum = term;
        for n in 1..=ITERATIONS {
            term *= x / (a + n as f64);
            sum += term;
            if term.abs() <= EPS * sum.abs() {
                let p = bounded_probability((log_scale + sum.ln()).exp())?;
                return Ok((p, 1.0 - p));
            }
        }
    } else {
        // Modified Lentz continued fraction evaluates the upper tail directly.
        let mut b = x + 1.0 - a;
        let mut c = 1.0 / TINY;
        let mut d = 1.0 / nonzero(b);
        let mut h = d;
        for n in 1..=ITERATIONS {
            let i = n as f64;
            let an = i * (a - i);
            b += 2.0;
            d = 1.0 / nonzero(an * d + b);
            c = nonzero(b + an / c);
            let delta = d * c;
            h *= delta;
            if (delta - 1.0).abs() <= EPS {
                if h <= 0.0 {
                    return Err("gamma continued fraction lost precision".into());
                }
                let q = bounded_probability((log_scale + h.ln()).exp())?;
                return Ok((1.0 - q, q));
            }
        }
    }
    Err("incomplete gamma did not converge".into())
}
pub fn gamma_p(a: f64, x: f64) -> NumericResult<f64> {
    Ok(gamma_pair(a, x)?.0)
}
pub fn gamma_q(a: f64, x: f64) -> NumericResult<f64> {
    Ok(gamma_pair(a, x)?.1)
}

fn beta_fraction(a: f64, b: f64, x: f64) -> NumericResult<f64> {
    let mut c = 1.0;
    let mut d = 1.0 / nonzero(1.0 - (a + b) * x / (a + 1.0));
    let mut h = d;
    for i in 1..=ITERATIONS {
        let m = i as f64;
        let den = a + 2.0 * m;
        let even = m * (b - m) * x / ((den - 1.0) * den);
        d = 1.0 / nonzero(1.0 + even * d);
        c = nonzero(1.0 + even / c);
        h *= d * c;
        let odd = -(a + m) * (a + b + m) * x / (den * (den + 1.0));
        d = 1.0 / nonzero(1.0 + odd * d);
        c = nonzero(1.0 + odd / c);
        let delta = d * c;
        h *= delta;
        if (delta - 1.0).abs() <= EPS {
            if h <= 0.0 {
                return Err("beta continued fraction lost precision".into());
            }
            return finite(h);
        }
    }
    Err("incomplete beta did not converge".into())
}
pub fn beta_i(a: f64, b: f64, x: f64) -> NumericResult<f64> {
    let lb = log_beta(a, b)?;
    probability(x)?;
    if x == 0.0 || x == 1.0 {
        return Ok(x);
    }
    let l = a * x.ln() + b * (-x).ln_1p() - lb;
    if x < (a + 1.0) / (a + b + 2.0) {
        bounded_probability((l + beta_fraction(a, b, x)?.ln() - a.ln()).exp())
    } else {
        let upper = bounded_probability((l + beta_fraction(b, a, 1.0 - x)?.ln() - b.ln()).exp())?;
        Ok(1.0 - upper)
    }
}
pub fn erf(x: f64) -> NumericResult<f64> {
    finite(x)?;
    if x.abs() < 1.0e-8 {
        return finite(2.0 / PI.sqrt() * x);
    }
    if x.abs() > 27.0 {
        return Ok(x.signum());
    }
    Ok(gamma_p(0.5, x * x)?.copysign(x))
}
pub fn erfc(x: f64) -> NumericResult<f64> {
    finite(x)?;
    if x.abs() > 27.0 {
        return Ok(if x < 0.0 { 2.0 } else { 0.0 });
    }
    let q = gamma_q(0.5, x * x)?;
    Ok(if x < 0.0 { 2.0 - q } else { q })
}
pub fn expit(x: f64) -> NumericResult<f64> {
    finite(x)?;
    if x >= 0.0 {
        Ok(1.0 / (1.0 + (-x).exp()))
    } else {
        let e = x.exp();
        Ok(e / (1.0 + e))
    }
}
pub fn logit(p: f64) -> NumericResult<f64> {
    open_probability(p)?;
    finite(p.ln() - (-p).ln_1p())
}
pub fn softplus(x: f64) -> NumericResult<f64> {
    finite(x)?;
    finite(x.max(0.0) + (-x.abs()).exp().ln_1p())
}
pub fn logaddexp(a: f64, b: f64) -> NumericResult<f64> {
    finite(a)?;
    finite(b)?;
    finite(a.max(b) + (-(a - b).abs()).exp().ln_1p())
}
pub fn sinc(x: f64) -> NumericResult<f64> {
    finite(x)?;
    if x == 0.0 {
        return Ok(1.0);
    }
    // Reduce phase before multiplication; integer inputs have exact zero.
    if x.fract() == 0.0 {
        return Ok(0.0);
    }
    if x.abs() < 1.0e-8 {
        return Ok(1.0);
    }
    finite((PI * (x % 2.0)).sin() / (PI * x))
}
