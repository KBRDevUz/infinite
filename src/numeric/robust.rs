//! Robust descriptive statistics, ranks, histograms and simple regression.
use super::{special::finite, NumericResult};
fn data(x: &[f64]) -> NumericResult<()> {
    if x.is_empty() || x.len() > 4096 || x.iter().any(|v| !v.is_finite()) {
        Err("nonempty bounded finite vector required".into())
    } else {
        Ok(())
    }
}
fn paired(x: &[f64], y: &[f64]) -> NumericResult<()> {
    data(x)?;
    data(y)?;
    if x.len() != y.len() {
        Err("vectors must have equal lengths".into())
    } else {
        Ok(())
    }
}
fn scale(x: &[f64]) -> f64 {
    x.iter().fold(0.0_f64, |a, b| a.max(b.abs()))
}
fn mean(x: &[f64]) -> NumericResult<f64> {
    data(x)?;
    let s = scale(x);
    if s == 0.0 {
        return Ok(0.0);
    }
    finite((x.iter().map(|v| v / s).sum::<f64>() / x.len() as f64).clamp(-1.0, 1.0) * s)
}
fn sorted(x: &[f64]) -> NumericResult<Vec<f64>> {
    data(x)?;
    let mut v = x.to_vec();
    v.sort_by(f64::total_cmp);
    Ok(v)
}
fn percentile(x: &[f64], p: f64) -> NumericResult<f64> {
    let at = p * (x.len() - 1) as f64;
    let i = at.floor() as usize;
    let t = at - i as f64;
    finite((1.0 - t) * x[i] + t * x[(i + 1).min(x.len() - 1)])
}
pub fn mad(x: &[f64]) -> NumericResult<f64> {
    let med = percentile(&sorted(x)?, 0.5)?;
    let deviations = x
        .iter()
        .map(|v| finite((v - med).abs()))
        .collect::<NumericResult<Vec<_>>>()?;
    percentile(&sorted(&deviations)?, 0.5)
}
pub fn iqr(x: &[f64]) -> NumericResult<f64> {
    let x = sorted(x)?;
    finite(percentile(&x, 0.75)? - percentile(&x, 0.25)?)
}
fn trim_count(n: usize, f: f64) -> NumericResult<usize> {
    if !(0.0..0.5).contains(&f) {
        return Err("trim fraction must be in [0,0.5)".into());
    }
    Ok((n as f64 * f).floor() as usize)
}
pub fn trimmed_mean(x: &[f64], f: f64) -> NumericResult<f64> {
    let x = sorted(x)?;
    let k = trim_count(x.len(), f)?;
    mean(&x[k..x.len() - k])
}
pub fn winsorized_mean(x: &[f64], f: f64) -> NumericResult<f64> {
    let mut x = sorted(x)?;
    let n = x.len();
    let k = trim_count(n, f)?;
    let (lo, hi) = (x[k], x[n - k - 1]);
    x[..k].fill(lo);
    x[n - k..].fill(hi);
    mean(&x)
}
fn centered(x: &[f64]) -> NumericResult<(Vec<f64>, f64, f64)> {
    data(x)?;
    let s = scale(x);
    if s == 0.0 {
        return Ok((vec![0.0; x.len()], 0.0, 0.0));
    }
    let avg = x.iter().map(|v| v / s).sum::<f64>() / x.len() as f64;
    let v = x.iter().map(|v| v / s - avg).collect();
    Ok((v, s, avg))
}
fn standardized(x: &[f64]) -> NumericResult<Vec<f64>> {
    let (v, _, _) = centered(x)?;
    // Rescale once more to avoid underflow in the variance of close samples.
    let s = scale(&v);
    if s == 0.0 {
        return Err("constant sample has undefined standardized moments".into());
    }
    let rms = (v.iter().map(|a| (a / s).powi(2)).sum::<f64>() / v.len() as f64).sqrt();
    v.iter().map(|a| finite((a / s) / rms)).collect()
}
pub fn skewness(x: &[f64]) -> NumericResult<f64> {
    let z = standardized(x)?;
    finite(z.iter().map(|v| v.powi(3)).sum::<f64>() / z.len() as f64)
}
pub fn excess_kurtosis(x: &[f64]) -> NumericResult<f64> {
    let z = standardized(x)?;
    finite(z.iter().map(|v| v.powi(4)).sum::<f64>() / z.len() as f64 - 3.0)
}
pub fn zscore(x: &[f64]) -> NumericResult<Vec<f64>> {
    standardized(x)
}
pub fn rank(x: &[f64]) -> NumericResult<Vec<f64>> {
    data(x)?;
    let mut idx = (0..x.len()).collect::<Vec<_>>();
    idx.sort_by(|&i, &j| x[i].total_cmp(&x[j]));
    let mut out = vec![0.0; x.len()];
    let mut i = 0;
    while i < idx.len() {
        let mut end = i + 1;
        while end < idx.len() && x[idx[end]] == x[idx[i]] {
            end += 1;
        }
        let avg = (i + 1 + end) as f64 * 0.5;
        for &j in &idx[i..end] {
            out[j] = avg;
        }
        i = end;
    }
    Ok(out)
}
fn correlation(x: &[f64], y: &[f64]) -> NumericResult<f64> {
    paired(x, y)?;
    let a = standardized(x)?;
    let b = standardized(y)?;
    finite((a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>() / a.len() as f64).clamp(-1.0, 1.0))
}
pub fn spearman(x: &[f64], y: &[f64]) -> NumericResult<f64> {
    paired(x, y)?;
    correlation(&rank(x)?, &rank(y)?)
}
pub fn entropy(x: &[f64]) -> NumericResult<f64> {
    data(x)?;
    if x.iter().any(|v| *v < 0.0) {
        return Err("entropy weights must be nonnegative".into());
    }
    let s = scale(x);
    if s == 0.0 {
        return Err("entropy weights cannot all be zero".into());
    }
    let total = x.iter().map(|v| v / s).sum::<f64>();
    finite(
        -x.iter()
            .map(|v| v / s / total)
            .filter(|p| *p > 0.0)
            .map(|p| p * p.ln())
            .sum::<f64>(),
    )
}
pub fn histogram(x: &[f64], bins: usize, lo: f64, hi: f64) -> NumericResult<Vec<f64>> {
    data(x)?;
    finite(lo)?;
    finite(hi)?;
    let width = finite(hi - lo)?;
    if bins == 0 || bins > 4096 || width <= 0.0 {
        return Err("invalid histogram bounds or bin count".into());
    }
    let mut counts = vec![0.0; bins];
    for &v in x {
        if (lo..=hi).contains(&v) {
            let index = (((v - lo) / width * bins as f64).floor() as usize).min(bins - 1);
            counts[index] += 1.0;
        }
    }
    Ok(counts)
}
pub fn linear_fit(x: &[f64], y: &[f64]) -> NumericResult<Vec<f64>> {
    paired(x, y)?;
    if x.len() < 2 {
        return Err("linear fit requires at least two samples".into());
    }
    let (a, sx, mx) = centered(x)?;
    let (b, sy, my) = centered(y)?;
    let ax = scale(&a);
    if ax == 0.0 {
        return Err("constant predictor has undefined slope".into());
    }
    if sy == 0.0 || scale(&b) == 0.0 {
        return Ok(vec![finite(my * sy)?, 0.0]);
    }
    let cov = a.iter().zip(&b).map(|(u, v)| u / ax * v).sum::<f64>();
    let var = a.iter().map(|u| (u / ax).powi(2)).sum::<f64>();
    let normalized = finite(cov / var / ax)?;
    let slope = finite(normalized * (sy / sx))?;
    let intercept = finite((my - normalized * mx) * sy)?;
    Ok(vec![intercept, slope])
}
pub fn linear_r2(x: &[f64], y: &[f64]) -> NumericResult<f64> {
    Ok(correlation(x, y)?.powi(2))
}
pub fn rmse(x: &[f64], y: &[f64]) -> NumericResult<f64> {
    paired(x, y)?;
    let diff = x
        .iter()
        .zip(y)
        .map(|(a, b)| finite(a - b))
        .collect::<NumericResult<Vec<_>>>()?;
    let s = scale(&diff);
    if s == 0.0 {
        return Ok(0.0);
    }
    finite((diff.iter().map(|v| (v / s).powi(2)).sum::<f64>() / diff.len() as f64).sqrt() * s)
}
pub fn mae(x: &[f64], y: &[f64]) -> NumericResult<f64> {
    paired(x, y)?;
    let diff = x
        .iter()
        .zip(y)
        .map(|(a, b)| finite((a - b).abs()))
        .collect::<NumericResult<Vec<_>>>()?;
    mean(&diff)
}
