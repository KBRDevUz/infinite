//! Parametric probability distributions, deterministic and bounded. No RNG.
use super::{special as s, NumericResult};
use std::f64::consts::{PI, SQRT_2};

fn loc_scale(x: f64, mu: f64, scale: f64) -> NumericResult<f64> {
    s::finite(x)?;
    s::finite(mu)?;
    s::positive(scale)?;
    // Infinite standardized values represent tails of finite inputs.
    let delta = x - mu;
    Ok(if delta.is_finite() {
        delta / scale
    } else {
        x / scale - mu / scale
    })
}
fn interval(lo: f64, hi: f64) -> NumericResult<f64> {
    s::finite(lo)?;
    s::finite(hi)?;
    let width = s::finite(hi - lo)?;
    s::positive(width)?;
    Ok(width)
}
pub fn normal_pdf(x: f64, mu: f64, sd: f64) -> NumericResult<f64> {
    let z = loc_scale(x, mu, sd)?;
    s::finite((-0.5 * z * z - 0.5 * (2.0 * PI).ln() - sd.ln()).exp())
}
fn normal_tail(z: f64) -> NumericResult<f64> {
    if z == f64::INFINITY {
        return Ok(0.0);
    }
    if z == f64::NEG_INFINITY {
        return Ok(1.0);
    }
    Ok(0.5 * s::erfc(z / SQRT_2)?)
}
pub fn normal_cdf(x: f64, mu: f64, sd: f64) -> NumericResult<f64> {
    normal_tail(-loc_scale(x, mu, sd)?)
}
pub fn normal_sf(x: f64, mu: f64, sd: f64) -> NumericResult<f64> {
    normal_tail(loc_scale(x, mu, sd)?)
}
pub fn normal_quantile(p: f64, mu: f64, sd: f64) -> NumericResult<f64> {
    s::open_probability(p)?;
    s::finite(mu)?;
    s::positive(sd)?;
    // Solve the smaller tail; avoids subtracting a CDF near 1.
    if p == 0.5 {
        return Ok(mu);
    }
    let tail = p.min(1.0 - p);
    if tail < 1.0e-300 {
        return Err("normal quantile probability below supported tail 1e-300".into());
    }
    let (mut lo, mut hi) = (0.0, 40.0);
    for _ in 0..100 {
        let mid = (lo + hi) * 0.5;
        if normal_tail(mid)? > tail {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let z = (lo + hi) * 0.5 * if p < 0.5 { -1.0 } else { 1.0 };
    s::finite(mu + sd * z)
}
pub fn uniform_pdf(x: f64, lo: f64, hi: f64) -> NumericResult<f64> {
    s::finite(x)?;
    let w = interval(lo, hi)?;
    s::finite(if x < lo || x > hi { 0.0 } else { 1.0 / w })
}
pub fn uniform_cdf(x: f64, lo: f64, hi: f64) -> NumericResult<f64> {
    s::finite(x)?;
    let w = interval(lo, hi)?;
    Ok(if x <= lo {
        0.0
    } else if x >= hi {
        1.0
    } else {
        (x - lo) / w
    })
}
pub fn uniform_quantile(p: f64, lo: f64, hi: f64) -> NumericResult<f64> {
    s::probability(p)?;
    let w = interval(lo, hi)?;
    s::finite(if p == 1.0 { hi } else { lo + p * w })
}
pub fn exponential_pdf(x: f64, rate: f64) -> NumericResult<f64> {
    s::finite(x)?;
    s::positive(rate)?;
    s::finite(if x < 0.0 {
        0.0
    } else {
        rate * (-rate * x).exp()
    })
}
pub fn exponential_cdf(x: f64, rate: f64) -> NumericResult<f64> {
    s::finite(x)?;
    s::positive(rate)?;
    Ok(if x <= 0.0 { 0.0 } else { -(-rate * x).exp_m1() })
}
pub fn exponential_quantile(p: f64, rate: f64) -> NumericResult<f64> {
    s::open_probability(p)?;
    s::positive(rate)?;
    s::finite(-(-p).ln_1p() / rate)
}
pub fn logistic_pdf(x: f64, mu: f64, scale: f64) -> NumericResult<f64> {
    let e = (-loc_scale(x, mu, scale)?.abs()).exp();
    s::finite(e / (1.0 + e).powi(2) / scale)
}
pub fn logistic_cdf(x: f64, mu: f64, scale: f64) -> NumericResult<f64> {
    let z = loc_scale(x, mu, scale)?;
    if z.is_infinite() {
        return Ok(if z > 0.0 { 1.0 } else { 0.0 });
    }
    s::expit(z)
}
pub fn logistic_quantile(p: f64, mu: f64, scale: f64) -> NumericResult<f64> {
    s::finite(mu)?;
    s::positive(scale)?;
    s::finite(mu + scale * s::logit(p)?)
}
pub fn laplace_pdf(x: f64, mu: f64, scale: f64) -> NumericResult<f64> {
    s::finite((-loc_scale(x, mu, scale)?.abs()).exp() * 0.5 / scale)
}
pub fn laplace_cdf(x: f64, mu: f64, scale: f64) -> NumericResult<f64> {
    let z = loc_scale(x, mu, scale)?;
    Ok(if z <= 0.0 {
        0.5 * z.exp()
    } else {
        1.0 - 0.5 * (-z).exp()
    })
}
pub fn laplace_quantile(p: f64, mu: f64, scale: f64) -> NumericResult<f64> {
    s::open_probability(p)?;
    s::finite(mu)?;
    s::positive(scale)?;
    s::finite(
        mu + scale
            * if p <= 0.5 {
                (2.0 * p).ln()
            } else {
                -(2.0 * (1.0 - p)).ln()
            },
    )
}
pub fn weibull_pdf(x: f64, a: f64, scale: f64) -> NumericResult<f64> {
    s::finite(x)?;
    s::shape(a)?;
    s::positive(scale)?;
    if x < 0.0 {
        return Ok(0.0);
    }
    if x == 0.0 {
        return if a > 1.0 {
            Ok(0.0)
        } else if a == 1.0 {
            s::finite(1.0 / scale)
        } else {
            Err("infinite density at zero".into())
        };
    }
    let log_z = x.ln() - scale.ln();
    let power = (a * log_z).exp();
    if power.is_infinite() {
        return Ok(0.0);
    }
    s::finite((a.ln() - scale.ln() + (a - 1.0) * log_z - power).exp())
}
pub fn weibull_cdf(x: f64, a: f64, scale: f64) -> NumericResult<f64> {
    s::finite(x)?;
    s::shape(a)?;
    s::positive(scale)?;
    Ok(if x <= 0.0 {
        0.0
    } else {
        -(-(a * (x.ln() - scale.ln())).exp()).exp_m1()
    })
}
pub fn weibull_quantile(p: f64, a: f64, scale: f64) -> NumericResult<f64> {
    s::open_probability(p)?;
    s::shape(a)?;
    s::positive(scale)?;
    s::finite((scale.ln() + (-(-p).ln_1p()).ln() / a).exp())
}
pub fn lognormal_pdf(x: f64, mu: f64, sd: f64) -> NumericResult<f64> {
    s::finite(x)?;
    s::finite(mu)?;
    s::positive(sd)?;
    if x <= 0.0 {
        return Ok(0.0);
    }
    let z = loc_scale(x.ln(), mu, sd)?;
    s::finite((-0.5 * z * z - 0.5 * (2.0 * PI).ln() - sd.ln() - x.ln()).exp())
}
pub fn lognormal_cdf(x: f64, mu: f64, sd: f64) -> NumericResult<f64> {
    s::finite(x)?;
    s::finite(mu)?;
    s::positive(sd)?;
    if x <= 0.0 {
        Ok(0.0)
    } else {
        normal_cdf(x.ln(), mu, sd)
    }
}
pub fn lognormal_quantile(p: f64, mu: f64, sd: f64) -> NumericResult<f64> {
    s::finite(normal_quantile(p, mu, sd)?.exp())
}
pub fn gamma_pdf(x: f64, a: f64, rate: f64) -> NumericResult<f64> {
    s::finite(x)?;
    s::shape(a)?;
    s::positive(rate)?;
    if x < 0.0 {
        return Ok(0.0);
    }
    if x == 0.0 {
        return if a > 1.0 {
            Ok(0.0)
        } else if a == 1.0 {
            Ok(rate)
        } else {
            Err("infinite density at zero".into())
        };
    }
    let z = rate * x;
    if z.is_infinite() {
        return Ok(0.0);
    }
    s::finite((rate.ln() + (a - 1.0) * (rate.ln() + x.ln()) - z - s::log_gamma(a)?).exp())
}
pub fn gamma_cdf(x: f64, a: f64, rate: f64) -> NumericResult<f64> {
    s::finite(x)?;
    s::shape(a)?;
    s::positive(rate)?;
    if x <= 0.0 {
        return Ok(0.0);
    }
    let z = x * rate;
    if z.is_infinite() {
        Ok(1.0)
    } else {
        s::gamma_p(a, z)
    }
}
pub fn gamma_sf(x: f64, a: f64, rate: f64) -> NumericResult<f64> {
    s::finite(x)?;
    s::shape(a)?;
    s::positive(rate)?;
    if x <= 0.0 {
        return Ok(1.0);
    }
    let z = x * rate;
    if z.is_infinite() {
        Ok(0.0)
    } else {
        s::gamma_q(a, z)
    }
}
pub fn beta_pdf(x: f64, a: f64, b: f64) -> NumericResult<f64> {
    s::finite(x)?;
    let lb = s::log_beta(a, b)?;
    if !(0.0..=1.0).contains(&x) {
        return Ok(0.0);
    }
    if x == 0.0 {
        return if a > 1.0 {
            Ok(0.0)
        } else if a == 1.0 {
            Ok(b)
        } else {
            Err("infinite density at zero".into())
        };
    }
    if x == 1.0 {
        return if b > 1.0 {
            Ok(0.0)
        } else if b == 1.0 {
            Ok(a)
        } else {
            Err("infinite density at one".into())
        };
    }
    s::finite(((a - 1.0) * x.ln() + (b - 1.0) * (-x).ln_1p() - lb).exp())
}
pub fn beta_cdf(x: f64, a: f64, b: f64) -> NumericResult<f64> {
    s::finite(x)?;
    s::shape(a)?;
    s::shape(b)?;
    s::beta_i(a, b, x.clamp(0.0, 1.0))
}
pub fn chi_square_pdf(x: f64, df: f64) -> NumericResult<f64> {
    gamma_pdf(x, df * 0.5, 0.5)
}
pub fn chi_square_cdf(x: f64, df: f64) -> NumericResult<f64> {
    gamma_cdf(x, df * 0.5, 0.5)
}
pub fn chi_square_sf(x: f64, df: f64) -> NumericResult<f64> {
    gamma_sf(x, df * 0.5, 0.5)
}
fn degrees(df: f64) -> NumericResult<()> {
    if (1.0e-3..=1000.0).contains(&df) {
        Ok(())
    } else {
        Err("degrees of freedom must be in 0.001..1000".into())
    }
}
pub fn student_t_pdf(x: f64, df: f64) -> NumericResult<f64> {
    s::finite(x)?;
    degrees(df)?;
    // log(1+x^2/df), without squaring an overflowing x.
    let z = x.abs() / df.sqrt();
    let log_t = if z.is_finite() && z < 1.0e150 {
        (z * z).ln_1p()
    } else {
        2.0 * x.abs().ln() - df.ln()
    };
    s::finite(
        (s::log_gamma((df + 1.0) * 0.5)?
            - s::log_gamma(df * 0.5)?
            - 0.5 * (df * PI).ln()
            - (df + 1.0) * 0.5 * log_t)
            .exp(),
    )
}
fn student_tail(x: f64, df: f64) -> NumericResult<f64> {
    s::finite(x)?;
    degrees(df)?;
    let z = x / df.sqrt();
    Ok(0.5 * s::beta_i(df * 0.5, 0.5, 1.0 / (1.0 + z * z))?)
}
pub fn student_t_cdf(x: f64, df: f64) -> NumericResult<f64> {
    let t = student_tail(x, df)?;
    Ok(if x < 0.0 { t } else { 1.0 - t })
}
pub fn student_t_sf(x: f64, df: f64) -> NumericResult<f64> {
    let t = student_tail(x, df)?;
    Ok(if x < 0.0 { 1.0 - t } else { t })
}
pub fn f_pdf(x: f64, d1: f64, d2: f64) -> NumericResult<f64> {
    s::finite(x)?;
    degrees(d1)?;
    degrees(d2)?;
    let a = d1 * 0.5;
    let b = d2 * 0.5;
    let ratio = d1 / d2;
    if x < 0.0 {
        return Ok(0.0);
    }
    if x == 0.0 {
        return if a > 1.0 {
            Ok(0.0)
        } else if a == 1.0 {
            Ok(1.0)
        } else {
            Err("infinite density at zero".into())
        };
    }
    let log_z = ratio.ln() + x.ln();
    s::finite(
        (a * ratio.ln() + (a - 1.0) * x.ln() - (a + b) * s::softplus(log_z)? - s::log_beta(a, b)?)
            .exp(),
    )
}
pub fn f_cdf(x: f64, d1: f64, d2: f64) -> NumericResult<f64> {
    s::finite(x)?;
    degrees(d1)?;
    degrees(d2)?;
    if x <= 0.0 {
        return Ok(0.0);
    }
    s::beta_i(d1 * 0.5, d2 * 0.5, s::expit(x.ln() + (d1 / d2).ln())?)
}
fn trials(n: i64, p: f64) -> NumericResult<()> {
    s::probability(p)?;
    if (0..=4096).contains(&n) {
        Ok(())
    } else {
        Err("binomial n must be in 0..4096".into())
    }
}
pub fn binomial_pmf(k: i64, n: i64, p: f64) -> NumericResult<f64> {
    trials(n, p)?;
    if k < 0 || k > n {
        return Ok(0.0);
    }
    if p == 0.0 {
        return Ok(if k == 0 { 1.0 } else { 0.0 });
    }
    if p == 1.0 {
        return Ok(if k == n { 1.0 } else { 0.0 });
    }
    if n == 0 {
        return Ok(1.0);
    }
    if k == 0 {
        return Ok((n as f64 * (-p).ln_1p()).exp());
    }
    if k == n {
        return Ok((n as f64 * p.ln()).exp());
    }
    let (k, n) = (k as f64, n as f64);
    let l = s::log_gamma(n + 1.0)? - s::log_gamma(k + 1.0)? - s::log_gamma(n - k + 1.0)?;
    s::bounded_probability((l + k * p.ln() + (n - k) * (-p).ln_1p()).exp())
}
pub fn binomial_cdf(k: i64, n: i64, p: f64) -> NumericResult<f64> {
    trials(n, p)?;
    if k < 0 {
        return Ok(0.0);
    }
    if k >= n || p == 0.0 {
        return Ok(1.0);
    }
    if p == 1.0 {
        return Ok(0.0);
    }
    if k == 0 {
        return Ok((n as f64 * (-p).ln_1p()).exp());
    }
    if k == n - 1 {
        return Ok(-(n as f64 * p.ln()).exp_m1());
    }
    s::beta_i((n - k) as f64, (k + 1) as f64, 1.0 - p)
}
fn poisson_rate(rate: f64) -> NumericResult<()> {
    if (0.0..=4096.0).contains(&rate) {
        Ok(())
    } else {
        Err("Poisson rate must be in 0..4096".into())
    }
}
pub fn poisson_pmf(k: i64, rate: f64) -> NumericResult<f64> {
    poisson_rate(rate)?;
    if k < 0 {
        return Ok(0.0);
    }
    if k > 4096 {
        return Err("Poisson k must be <=4096".into());
    }
    if rate == 0.0 {
        return Ok(if k == 0 { 1.0 } else { 0.0 });
    }
    if k == 0 {
        return Ok((-rate).exp());
    }
    s::bounded_probability(((k as f64) * rate.ln() - rate - s::log_gamma(k as f64 + 1.0)?).exp())
}
pub fn poisson_cdf(k: i64, rate: f64) -> NumericResult<f64> {
    poisson_rate(rate)?;
    if k < 0 {
        return Ok(0.0);
    }
    if k > 4096 {
        return Err("Poisson k must be <=4096".into());
    }
    s::gamma_q(k as f64 + 1.0, rate)
}
fn geometric_probability(p: f64) -> NumericResult<()> {
    s::probability(p)?;
    s::positive(p)
}
pub fn geometric_pmf(k: i64, p: f64) -> NumericResult<f64> {
    geometric_probability(p)?;
    if k < 1 {
        return Ok(0.0);
    }
    if k == 1 {
        return Ok(p);
    }
    if p == 1.0 {
        return Ok(0.0);
    }
    s::finite(p * ((k - 1) as f64 * (-p).ln_1p()).exp())
}
pub fn geometric_cdf(k: i64, p: f64) -> NumericResult<f64> {
    geometric_probability(p)?;
    if k < 1 {
        return Ok(0.0);
    }
    if p == 1.0 {
        return Ok(1.0);
    }
    Ok(-(k as f64 * (-p).ln_1p()).exp_m1())
}
