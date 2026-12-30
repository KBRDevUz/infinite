//! Radix-2 transforms and bounded discrete signal processing.
use super::{special::finite, NumericResult};
use std::f64::consts::TAU;

const MAX_FFT: usize = 1024;
const MAX_VECTOR: usize = 4096;
const MAX_PRODUCTS: usize = 1_048_576;
fn samples(x: &[f64]) -> NumericResult<()> {
    if x.is_empty() || x.len() > MAX_VECTOR || x.iter().any(|v| !v.is_finite()) {
        Err("nonempty bounded finite signal required".into())
    } else {
        Ok(())
    }
}
fn pairs(x: &[f64]) -> NumericResult<()> {
    samples(x)?;
    if !x.len().is_multiple_of(2) {
        return Err("interleaved complex samples require even length".into());
    }
    Ok(())
}
fn checked(x: Vec<f64>) -> NumericResult<Vec<f64>> {
    samples(&x)?;
    Ok(x)
}
fn transform(mut data: Vec<f64>, inverse: bool) -> NumericResult<Vec<f64>> {
    pairs(&data)?;
    let n = data.len() / 2;
    if n > MAX_FFT || !n.is_power_of_two() {
        return Err("FFT length must be a power of two in 1..1024".into());
    }
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            data.swap(i * 2, j * 2);
            data.swap(i * 2 + 1, j * 2 + 1);
        }
    }
    let mut width = 2;
    while width <= n {
        for start in (0..n).step_by(width) {
            for k in 0..width / 2 {
                let a = 2 * (start + k);
                let b = 2 * (start + k + width / 2);
                let theta = TAU * (k as f64) / (width as f64) * if inverse { 1.0 } else { -1.0 };
                let (sin, cos) = theta.sin_cos();
                let re = finite(cos * data[b] - sin * data[b + 1])?;
                let im = finite(sin * data[b] + cos * data[b + 1])?;
                let (ar, ai) = (data[a], data[a + 1]);
                data[a] = finite(ar + re)?;
                data[a + 1] = finite(ai + im)?;
                data[b] = finite(ar - re)?;
                data[b + 1] = finite(ai - im)?;
            }
        }
        width *= 2;
    }
    if inverse {
        for x in &mut data {
            *x /= n as f64;
        }
    }
    checked(data)
}
pub fn fft(x: &[f64]) -> NumericResult<Vec<f64>> {
    samples(x)?;
    if x.len() > MAX_FFT || !x.len().is_power_of_two() {
        return Err("FFT length must be a power of two in 1..1024".into());
    }
    transform(x.iter().flat_map(|&v| [v, 0.0]).collect(), false)
}
pub fn fft_complex(x: &[f64]) -> NumericResult<Vec<f64>> {
    transform(x.to_vec(), false)
}
pub fn ifft(x: &[f64]) -> NumericResult<Vec<f64>> {
    transform(x.to_vec(), true)
}
pub fn magnitude(x: &[f64]) -> NumericResult<Vec<f64>> {
    pairs(x)?;
    checked(
        x.as_chunks::<2>()
            .0
            .iter()
            .map(|p| p[0].hypot(p[1]))
            .collect(),
    )
}
pub fn phase(x: &[f64]) -> NumericResult<Vec<f64>> {
    pairs(x)?;
    checked(
        x.as_chunks::<2>()
            .0
            .iter()
            .map(|p| p[1].atan2(p[0]))
            .collect(),
    )
}
pub fn power(x: &[f64]) -> NumericResult<Vec<f64>> {
    pairs(x)?;
    checked(
        x.as_chunks::<2>()
            .0
            .iter()
            .map(|p| p[0] * p[0] + p[1] * p[1])
            .collect(),
    )
}
fn convolution(x: &[f64], y: &[f64], reverse: bool) -> NumericResult<Vec<f64>> {
    samples(x)?;
    samples(y)?;
    let n = x.len() + y.len() - 1;
    if n > MAX_VECTOR || x.len() * y.len() > MAX_PRODUCTS {
        return Err("convolution size/work limit exceeded".into());
    }
    let mut out = vec![0.0; n];
    for (i, &a) in x.iter().enumerate() {
        for (j, &b) in y.iter().enumerate() {
            let k = i + if reverse { y.len() - 1 - j } else { j };
            out[k] = finite(out[k] + a * b)?;
        }
    }
    checked(out)
}
pub fn convolve(x: &[f64], y: &[f64]) -> NumericResult<Vec<f64>> {
    convolution(x, y, false)
}
pub fn correlate(x: &[f64], y: &[f64]) -> NumericResult<Vec<f64>> {
    convolution(x, y, true)
}
pub fn autocorrelate(x: &[f64]) -> NumericResult<Vec<f64>> {
    correlate(x, x)
}
pub fn moving_average(x: &[f64], width: usize) -> NumericResult<Vec<f64>> {
    samples(x)?;
    if width == 0 || width > x.len() || width * (x.len() - width + 1) > MAX_PRODUCTS {
        return Err("invalid moving average window or work limit".into());
    }
    let mut out = Vec::with_capacity(x.len() - width + 1);
    for w in x.windows(width) {
        out.push(finite(w.iter().map(|v| v / width as f64).sum())?);
    }
    checked(out)
}
pub fn ema(x: &[f64], alpha: f64) -> NumericResult<Vec<f64>> {
    samples(x)?;
    if !(0.0..=1.0).contains(&alpha) {
        return Err("EMA alpha must be in [0,1]".into());
    }
    let mut out = Vec::with_capacity(x.len());
    let mut previous = x[0];
    out.push(previous);
    for &v in &x[1..] {
        previous = finite(alpha * v + (1.0 - alpha) * previous)?;
        out.push(previous);
    }
    checked(out)
}
fn window(n: usize, kind: u8) -> NumericResult<Vec<f64>> {
    if n == 0 || n > MAX_VECTOR {
        return Err("window length must be in 1..4096".into());
    }
    if n == 1 {
        return Ok(vec![1.0]);
    }
    checked(
        (0..n)
            .map(|i| {
                let a = TAU * (i as f64) / (n - 1) as f64;
                match kind {
                    0 => 0.5 - 0.5 * a.cos(),
                    1 => 0.54 - 0.46 * a.cos(),
                    _ => 0.42 - 0.5 * a.cos() + 0.08 * (2.0 * a).cos(),
                }
            })
            .collect(),
    )
}
pub fn hann(n: usize) -> NumericResult<Vec<f64>> {
    window(n, 0)
}
pub fn hamming(n: usize) -> NumericResult<Vec<f64>> {
    window(n, 1)
}
pub fn blackman(n: usize) -> NumericResult<Vec<f64>> {
    window(n, 2)
}
