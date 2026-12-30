//! Numerical analysis of samples; explicit finite grids and bounded work.
use super::NumericResult;
fn finite(x: f64) -> NumericResult<f64> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err("non-finite sampled result".into())
    }
}
fn grid(xs: &[f64], ys: &[f64]) -> NumericResult<()> {
    if xs.len() != ys.len()
        || xs.len() < 2
        || xs.len() > 4096
        || xs.iter().chain(ys).any(|v| !v.is_finite())
        || xs
            .windows(2)
            .any(|p| p[0] >= p[1] || !(p[1] - p[0]).is_finite())
    {
        return Err("equal finite arrays with 2..4096 strictly increasing nodes required".into());
    }
    Ok(())
}
fn samples(y: &[f64], step: f64, min: usize) -> NumericResult<()> {
    if y.len() < min
        || y.len() > 4096
        || y.iter().any(|x| !x.is_finite())
        || !step.is_finite()
        || step <= 0.0
    {
        return Err("invalid sample count or step".into());
    }
    Ok(())
}
pub fn trapezoid(xs: &[f64], ys: &[f64]) -> NumericResult<f64> {
    grid(xs, ys)?;
    xs.windows(2)
        .zip(ys.windows(2))
        .try_fold(0.0, |acc, (x, y)| {
            finite(acc + (x[1] - x[0]) * (y[0] * 0.5 + y[1] * 0.5))
        })
}
pub fn cumulative_trapezoid(xs: &[f64], ys: &[f64]) -> NumericResult<Vec<f64>> {
    grid(xs, ys)?;
    let mut out = Vec::with_capacity(xs.len());
    out.push(0.0);
    for (x, y) in xs.windows(2).zip(ys.windows(2)) {
        out.push(finite(
            out[out.len() - 1] + (x[1] - x[0]) * (y[0] * 0.5 + y[1] * 0.5),
        )?);
    }
    Ok(out)
}
pub fn simpson(ys: &[f64], step: f64) -> NumericResult<f64> {
    samples(ys, step, 3)?;
    if ys.len() & 1 == 0 {
        return Err("Simpson requires odd sample count".into());
    }
    let mut sum = 0.0;
    for k in (0..ys.len() - 2).step_by(2) {
        sum = finite(sum + step * (ys[k] / 3.0 + ys[k + 1] * (4.0 / 3.0) + ys[k + 2] / 3.0))?;
    }
    Ok(sum)
}
pub fn gradient(xs: &[f64], ys: &[f64]) -> NumericResult<Vec<f64>> {
    grid(xs, ys)?;
    let slopes = xs
        .windows(2)
        .zip(ys.windows(2))
        .map(|(x, y)| finite((y[1] - y[0]) / (x[1] - x[0])))
        .collect::<NumericResult<Vec<_>>>()?;
    let mut output = vec![slopes[0]];
    for i in 1..xs.len() - 1 {
        let left = xs[i] - xs[i - 1];
        let right = xs[i + 1] - xs[i];
        let scale = left.max(right);
        let (l, r) = (left / scale, right / scale);
        output.push(finite(
            (r / (l + r)) * slopes[i - 1] + (l / (l + r)) * slopes[i],
        )?);
    }
    output.push(slopes[slopes.len() - 1]);
    Ok(output)
}
pub fn linear(xs: &[f64], ys: &[f64], query: f64) -> NumericResult<f64> {
    grid(xs, ys)?;
    linear_checked(xs, ys, query)
}
fn linear_checked(xs: &[f64], ys: &[f64], query: f64) -> NumericResult<f64> {
    if !query.is_finite() || query < xs[0] || query > xs[xs.len() - 1] {
        return Err("query outside interpolation grid".into());
    }
    match xs.binary_search_by(|v| v.partial_cmp(&query).expect("finite values")) {
        Ok(i) => Ok(ys[i]),
        Err(i) => {
            let t = (query - xs[i - 1]) / (xs[i] - xs[i - 1]);
            finite((1.0 - t) * ys[i - 1] + t * ys[i])
        }
    }
}
pub fn resample(xs: &[f64], ys: &[f64], queries: &[f64]) -> NumericResult<Vec<f64>> {
    grid(xs, ys)?;
    if queries.len() > 4096 {
        return Err("resampling limit exceeded".into());
    }
    queries.iter().map(|&x| linear_checked(xs, ys, x)).collect()
}
pub fn central_difference(y: &[f64], step: f64) -> NumericResult<Vec<f64>> {
    samples(y, step, 3)?;
    y.windows(3)
        .map(|p| finite((p[2] * 0.5 - p[0] * 0.5) / step))
        .collect()
}
pub fn second_difference(y: &[f64], step: f64) -> NumericResult<Vec<f64>> {
    samples(y, step, 3)?;
    y.windows(3)
        .map(|p| finite((((p[2] - p[1]) / step) - ((p[1] - p[0]) / step)) / step))
        .collect()
}
