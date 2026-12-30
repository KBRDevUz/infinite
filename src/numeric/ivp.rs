//! General bounded explicit ODE systems, adaptive and implicit integration,
//! constant-coefficient linear BVP, and a stable 1D heat stencil.
use super::{matrix::Matrix, special::finite, NumericResult};

const MAX_DIM: usize = 16;
const MAX_TOKENS: usize = 256;
const MAX_WORK: usize = 4_000_000;
const MAX_TRIALS: usize = 20_000;

#[derive(Clone, Copy)]
enum Op {
    Number(f64),
    Time,
    State(usize),
    Unary(fn(f64) -> f64),
    Binary(fn(f64, f64) -> f64),
}

struct System {
    equations: Vec<Vec<Op>>,
    work: usize,
}

impl System {
    fn parse(source: &str, dimension: usize) -> NumericResult<Self> {
        if source.len() > 16_384 || !(1..=MAX_DIM).contains(&dimension) {
            return Err("ODE source length or state dimension exceeded".into());
        }
        let mut equations = Vec::new();
        for equation in source.split(';') {
            let mut code = Vec::new();
            let mut depth = 0usize;
            for token in equation.split_whitespace() {
                let op = match token {
                    "t" => Op::Time,
                    "pi" => Op::Number(std::f64::consts::PI),
                    "+" => Op::Binary(|a, b| a + b),
                    "-" => Op::Binary(|a, b| a - b),
                    "*" => Op::Binary(|a, b| a * b),
                    "/" => Op::Binary(|a, b| a / b),
                    "^" => Op::Binary(f64::powf),
                    "min" => Op::Binary(f64::min),
                    "max" => Op::Binary(f64::max),
                    "neg" => Op::Unary(|a| -a),
                    "abs" => Op::Unary(f64::abs),
                    "sqrt" => Op::Unary(f64::sqrt),
                    "sin" => Op::Unary(f64::sin),
                    "cos" => Op::Unary(f64::cos),
                    "tan" => Op::Unary(f64::tan),
                    "exp" => Op::Unary(f64::exp),
                    "ln" => Op::Unary(f64::ln),
                    "sinh" => Op::Unary(f64::sinh),
                    "cosh" => Op::Unary(f64::cosh),
                    "tanh" => Op::Unary(f64::tanh),
                    _ => {
                        if let Some(index) = token.strip_prefix('y') {
                            let i = index
                                .parse::<usize>()
                                .map_err(|_| "invalid ODE state index")?;
                            if i >= dimension {
                                return Err("ODE state index out of range".into());
                            }
                            Op::State(i)
                        } else {
                            let value = token
                                .parse::<f64>()
                                .map_err(|_| format!("unknown ODE token '{token}'"))?;
                            Op::Number(finite(value)?)
                        }
                    }
                };
                match op {
                    Op::Unary(_) if depth == 0 => return Err("ODE stack underflow".into()),
                    Op::Binary(_) if depth < 2 => return Err("ODE stack underflow".into()),
                    Op::Unary(_) => {}
                    Op::Binary(_) => depth -= 1,
                    _ => depth += 1,
                }
                code.push(op);
                if code.len() > MAX_TOKENS {
                    return Err("ODE equation token limit exceeded".into());
                }
            }
            if depth != 1 || equations.len() == dimension {
                return Err("ODE requires one expression per state component".into());
            }
            equations.push(code);
        }
        if equations.len() != dimension {
            return Err("ODE equation and state counts differ".into());
        }
        Ok(Self {
            equations,
            work: MAX_WORK,
        })
    }

    fn rhs(&mut self, t: f64, y: &[f64]) -> NumericResult<Vec<f64>> {
        finite(t)?;
        let mut out = Vec::with_capacity(y.len());
        let mut stack = Vec::with_capacity(MAX_TOKENS);
        for code in &self.equations {
            self.work = self
                .work
                .checked_sub(code.len() + 1)
                .ok_or("ODE evaluation budget exceeded")?;
            for op in code {
                let value = match *op {
                    Op::Number(n) => n,
                    Op::Time => t,
                    Op::State(i) => y[i],
                    Op::Unary(f) => f(stack.pop().expect("validated equation")),
                    Op::Binary(f) => {
                        let b = stack.pop().expect("validated equation");
                        let a = stack.pop().expect("validated equation");
                        f(a, b)
                    }
                };
                stack.push(finite(value)?);
            }
            out.push(stack.pop().expect("validated equation"));
        }
        Ok(out)
    }
}

fn grid(initial: &[f64], start: f64, end: f64, samples: usize) -> NumericResult<()> {
    if !(1..=MAX_DIM).contains(&initial.len()) || samples == 0 || samples >= 4096 / initial.len() {
        return Err("ODE state or output grid size exceeds limit".into());
    }
    for &v in initial {
        finite(v)?;
    }
    finite(start)?;
    finite(end)?;
    finite(end - start)?;
    Ok(())
}

fn target(start: f64, end: f64, index: usize, samples: usize) -> f64 {
    if index == samples {
        end
    } else {
        start + (end - start) * (index as f64 / samples as f64)
    }
}

fn shifted(y: &[f64], k: &[f64], h: f64) -> NumericResult<Vec<f64>> {
    y.iter().zip(k).map(|(&v, &d)| finite(v + h * d)).collect()
}

fn explicit(
    system: &mut System,
    t: f64,
    y: &[f64],
    h: f64,
    method: &str,
) -> NumericResult<Vec<f64>> {
    let a = system.rhs(t, y)?;
    if method == "euler" {
        return shifted(y, &a, h);
    }
    if method == "heun" {
        let b = system.rhs(t + h, &shifted(y, &a, h)?)?;
        return y
            .iter()
            .zip(a.iter().zip(b))
            .map(|(&v, (&a, b))| finite(v + h * (a * 0.5 + b * 0.5)))
            .collect();
    }
    let b = system.rhs(t + h * 0.5, &shifted(y, &a, h * 0.5)?)?;
    if method == "midpoint" {
        return shifted(y, &b, h);
    }
    let c = system.rhs(t + h * 0.5, &shifted(y, &b, h * 0.5)?)?;
    let d = system.rhs(t + h, &shifted(y, &c, h)?)?;
    (0..y.len())
        .map(|i| finite(y[i] + h * (a[i] / 6.0 + b[i] / 3.0 + c[i] / 3.0 + d[i] / 6.0)))
        .collect()
}

pub fn fixed(
    source: &str,
    initial: &[f64],
    start: f64,
    end: f64,
    samples: usize,
    method: &str,
) -> NumericResult<Vec<f64>> {
    grid(initial, start, end, samples)?;
    if !matches!(method, "euler" | "midpoint" | "heun" | "rk4") {
        return Err("unknown fixed ODE method".into());
    }
    let mut system = System::parse(source, initial.len())?;
    let mut t = start;
    let mut y = initial.to_vec();
    let mut out = y.clone();
    for sample in 1..=samples {
        let next = target(start, end, sample, samples);
        if next == t && start != end {
            return Err("ODE time grid cannot advance".into());
        }
        if next != t {
            y = explicit(&mut system, t, &y, next - t, method)?;
        }
        t = next;
        out.extend_from_slice(&y);
    }
    Ok(out)
}

// Backward Euler: solve z - y - h*f(t+h,z)=0 with a numerical Newton
// Jacobian. Starting at y avoids an enormous explicit predictor on stiff modes.
fn implicit(system: &mut System, t: f64, y: &[f64], h: f64) -> NumericResult<Vec<f64>> {
    let mut z = y.to_vec();
    let n = z.len();
    for _ in 0..12 {
        let f = system.rhs(t + h, &z)?;
        let residual: Vec<_> = (0..n)
            .map(|i| finite(z[i] - y[i] - h * f[i]))
            .collect::<NumericResult<_>>()?;
        if residual
            .iter()
            .zip(&z)
            .all(|(&r, &v)| r.abs() <= 2e-13 * (1.0 + v.abs()))
        {
            return Ok(z);
        }
        let mut jacobian = vec![0.0; n * n];
        for j in 0..n {
            let mut probe = z.clone();
            probe[j] = finite(z[j] + f64::EPSILON.sqrt() * (1.0 + z[j].abs()))?;
            let delta = probe[j] - z[j];
            let shifted = system.rhs(t + h, &probe)?;
            for i in 0..n {
                let identity = if i == j { 1.0 } else { 0.0 };
                jacobian[i * n + j] = finite(identity - h * (shifted[i] - f[i]) / delta)?;
            }
        }
        let correction = Matrix::new(n, n, jacobian)?.solve(&Matrix::new(n, 1, residual)?)?;
        for (v, &c) in z.iter_mut().zip(correction.data()) {
            *v = finite(*v - c)?;
        }
    }
    Err("implicit ODE Newton convergence failed".into())
}

fn step(system: &mut System, t: f64, y: &[f64], h: f64, stiff: bool) -> NumericResult<Vec<f64>> {
    if stiff {
        implicit(system, t, y, h)
    } else {
        explicit(system, t, y, h, "rk4")
    }
}

fn estimate(
    system: &mut System,
    t: f64,
    y: &[f64],
    h: f64,
    stiff: bool,
) -> NumericResult<(Vec<f64>, Vec<f64>)> {
    let coarse = step(system, t, y, h, stiff)?;
    let middle = step(system, t, y, h * 0.5, stiff)?;
    let fine = step(system, t + h * 0.5, &middle, h * 0.5, stiff)?;
    Ok((coarse, fine))
}

/// Adaptive step doubling; output samples are reached exactly by clipping
/// internal steps. Explicit RK4 uses Richardson correction; implicit Euler
/// retains the stable two-half-step solution.
pub fn adaptive(
    source: &str,
    initial: &[f64],
    start: f64,
    end: f64,
    samples: usize,
    tolerance: &[f64],
    stiff: bool,
) -> NumericResult<Vec<f64>> {
    grid(initial, start, end, samples)?;
    let [atol, rtol] = tolerance else {
        return Err("ODE tolerance must contain absolute and relative values".into());
    };
    if !atol.is_finite() || !rtol.is_finite() || *atol <= 0.0 || *rtol <= 0.0 || *rtol > 1.0 {
        return Err("invalid ODE tolerance".into());
    }
    let mut system = System::parse(source, initial.len())?;
    let mut y = initial.to_vec();
    let mut out = y.clone();
    let mut t = start;
    let mut h = (end - start) / samples as f64;
    let divisor = if stiff { 1.0 } else { 15.0 };
    let exponent = if stiff { -0.5 } else { -0.2 };
    let mut trials = MAX_TRIALS;
    for sample in 1..=samples {
        let next = target(start, end, sample, samples);
        if next == t && start != end {
            return Err("ODE time grid cannot advance".into());
        }
        while t != next {
            trials = trials
                .checked_sub(1)
                .ok_or("ODE adaptive trial limit exceeded")?;
            let remaining = next - t;
            if h.abs() > remaining.abs() {
                h = remaining;
            }
            if h == 0.0 || t + h == t || h * 0.5 == 0.0 {
                return Err("ODE adaptive step cannot advance".into());
            }
            let (coarse, fine) = match estimate(&mut system, t, &y, h, stiff) {
                Ok(value) => value,
                Err(_) if stiff && system.work > MAX_TOKENS * 2 => {
                    h *= 0.25;
                    continue;
                }
                Err(error) => return Err(error),
            };
            let mut error = 0.0_f64;
            for i in 0..y.len() {
                let scale = finite(*atol + *rtol * y[i].abs().max(fine[i].abs()))?;
                error = error.max(finite((fine[i] - coarse[i]).abs() / divisor / scale)?);
            }
            if error <= 1.0 {
                y = if stiff {
                    fine
                } else {
                    (0..y.len())
                        .map(|i| finite(fine[i] + (fine[i] - coarse[i]) / divisor))
                        .collect::<NumericResult<_>>()?
                };
                t = if h == remaining { next } else { finite(t + h)? };
            }
            let factor = if error == 0.0 {
                4.0
            } else {
                (0.9 * error.powf(exponent)).clamp(0.1, 4.0)
            };
            h *= factor;
            if !h.is_finite() {
                h = remaining;
            }
        }
        out.extend_from_slice(&y);
    }
    Ok(out)
}

/// Central differences for y'' + p*y' + q*y = r, with Dirichlet endpoints.
/// The coefficient vector is [p,q,r], interval is [a,b], boundary is [ya,yb].
pub fn linear_bvp(
    coefficients: &[f64],
    interval: &[f64],
    boundary: &[f64],
    cells: usize,
) -> NumericResult<Vec<f64>> {
    let [p, q, r] = coefficients else {
        return Err("BVP requires three constant coefficients".into());
    };
    let [a, b] = interval else {
        return Err("BVP requires two interval endpoints".into());
    };
    let [left, right] = boundary else {
        return Err("BVP requires two boundary values".into());
    };
    for &v in coefficients.iter().chain(interval).chain(boundary) {
        finite(v)?;
    }
    if !(2..=65).contains(&cells) || b <= a {
        return Err("BVP needs 2..65 cells on an increasing interval".into());
    }
    let h = finite((b - a) / cells as f64)?;
    let h2 = finite(h * h)?;
    if h2 == 0.0 {
        return Err("BVP mesh is too small".into());
    }
    let lower = finite(1.0 - p * h * 0.5)?;
    let upper = finite(1.0 + p * h * 0.5)?;
    let diagonal = finite(-2.0 + q * h2)?;
    let n = cells - 1;
    let mut matrix = vec![0.0; n * n];
    let mut rhs = vec![finite(r * h2)?; n];
    for i in 0..n {
        matrix[i * n + i] = diagonal;
        if i > 0 {
            matrix[i * n + i - 1] = lower;
        } else {
            rhs[i] = finite(rhs[i] - lower * left)?;
        }
        if i + 1 < n {
            matrix[i * n + i + 1] = upper;
        } else {
            rhs[i] = finite(rhs[i] - upper * right)?;
        }
    }
    let solution = Matrix::new(n, n, matrix)?.solve(&Matrix::new(n, 1, rhs)?)?;
    let mut out = vec![*left];
    out.extend_from_slice(solution.data());
    out.push(*right);
    Ok(out)
}

/// Explicit heat equation with fixed endpoint temperatures, uniform grid,
/// Courant number diffusivity * dt/dx^2 <= 1/2.
pub fn heat(
    initial: &[f64],
    diffusivity: f64,
    dt_over_dx2: f64,
    steps: usize,
) -> NumericResult<Vec<f64>> {
    finite(diffusivity)?;
    finite(dt_over_dx2)?;
    let ratio = finite(diffusivity * dt_over_dx2)?;
    if initial.len() < 3
        || initial.len() > 4096
        || steps >= 4096 / initial.len()
        || diffusivity < 0.0
        || dt_over_dx2 < 0.0
        || ratio > 0.5
    {
        return Err("heat equation requires bounded stable mesh (ratio <= 0.5)".into());
    }
    for &v in initial {
        finite(v)?;
    }
    let mut current = initial.to_vec();
    let mut next = current.clone();
    let mut output = current.clone();
    for _ in 0..steps {
        for i in 1..current.len() - 1 {
            next[i] = finite(
                ratio * current[i - 1] + (1.0 - 2.0 * ratio) * current[i] + ratio * current[i + 1],
            )?;
        }
        std::mem::swap(&mut current, &mut next);
        output.extend_from_slice(&current);
    }
    Ok(output)
}

/// Two-state Dirichlet shooting: vary initial y1 until final y0 matches.
/// One expression interpreter/work budget is shared across all RK4 trials.
pub fn shooting(
    source: &str,
    interval: &[f64],
    boundary: &[f64],
    bracket: &[f64],
    samples: usize,
    tolerance: f64,
) -> NumericResult<Vec<f64>> {
    let [start, end] = *interval else {
        return Err("shooting requires [start,end]".into());
    };
    let [left, right] = *boundary else {
        return Err("shooting requires [left,right]".into());
    };
    let [mut low, mut high] = *bracket else {
        return Err("shooting requires two initial derivative bounds".into());
    };
    for v in [left, right, low, high, tolerance] {
        finite(v)?;
    }
    grid(&[left, low], start, end, samples)?;
    if start == end || low >= high || tolerance <= 0.0 {
        return Err(
            "shooting requires a nonzero interval, ordered bracket and positive tolerance".into(),
        );
    }
    let mut system = System::parse(source, 2)?;
    let mut trial = |slope: f64| -> NumericResult<(f64, Vec<f64>)> {
        let mut state = vec![left, slope];
        let mut values = vec![left];
        let mut t = start;
        for i in 1..=samples {
            let next = target(start, end, i, samples);
            if next == t {
                return Err("shooting time grid cannot advance".into());
            }
            state = explicit(&mut system, t, &state, next - t, "rk4")?;
            values.push(state[0]);
            t = next;
        }
        Ok((finite(state[0] - right)?, values))
    };
    let (mut f_low, low_values) = trial(low)?;
    if f_low.abs() <= tolerance {
        return Ok(low_values);
    }
    let (f_high, high_values) = trial(high)?;
    if f_high.abs() <= tolerance {
        return Ok(high_values);
    }
    if f_low.signum() == f_high.signum() {
        return Err("shooting bracket does not straddle the boundary residual".into());
    }
    for _ in 0..64 {
        let middle = finite(low * 0.5 + high * 0.5)?;
        if middle == low || middle == high {
            break;
        }
        let (residual, values) = trial(middle)?;
        if residual.abs() <= tolerance {
            return Ok(values);
        }
        if residual.signum() == f_low.signum() {
            low = middle;
            f_low = residual;
        } else {
            high = middle;
        }
    }
    Err("shooting failed to meet residual tolerance".into())
}

/// Fixed Dirichlet boundaries, centered wave stencil, Courant c*dt/dx <= 1.
/// Initial velocities at both endpoints must be zero.
pub fn wave(
    initial: &[f64],
    velocity: &[f64],
    courant: f64,
    dt: f64,
    steps: usize,
) -> NumericResult<Vec<f64>> {
    finite(courant)?;
    finite(dt)?;
    let n = initial.len();
    if !(3..=4096).contains(&n)
        || velocity.len() != n
        || steps >= 4096 / n
        || !(0.0..=1.0).contains(&courant)
        || dt <= 0.0
        || velocity[0] != 0.0
        || velocity[n - 1] != 0.0
    {
        return Err(
            "wave requires a bounded stable grid, positive dt and fixed endpoint velocities".into(),
        );
    }
    for &v in initial.iter().chain(velocity) {
        finite(v)?;
    }
    let mut output = initial.to_vec();
    if steps == 0 {
        return Ok(output);
    }
    let ratio = courant * courant;
    let mut previous = initial.to_vec();
    let mut current = previous.clone();
    for i in 1..n - 1 {
        current[i] = finite(
            previous[i]
                + dt * velocity[i]
                + ratio * 0.5 * (previous[i - 1] - 2.0 * previous[i] + previous[i + 1]),
        )?;
    }
    output.extend_from_slice(&current);
    let mut next = current.clone();
    for _ in 1..steps {
        for i in 1..n - 1 {
            next[i] = finite(
                2.0 * current[i] - previous[i]
                    + ratio * (current[i - 1] - 2.0 * current[i] + current[i + 1]),
            )?;
        }
        std::mem::swap(&mut previous, &mut current);
        std::mem::swap(&mut current, &mut next);
        output.extend_from_slice(&current);
    }
    Ok(output)
}

/// Rectangular row-major heat grid; rx+ry <= 1/2; fixed perimeter.
pub fn heat2d(
    initial: &[f64],
    width: usize,
    rx: f64,
    ry: f64,
    steps: usize,
) -> NumericResult<Vec<f64>> {
    finite(rx)?;
    finite(ry)?;
    let n = initial.len();
    if !(3..=4096).contains(&n)
        || width < 3
        || !n.is_multiple_of(width)
        || n / width < 3
        || steps >= 4096 / n
        || rx < 0.0
        || ry < 0.0
        || rx + ry > 0.5
    {
        return Err("2D heat requires a bounded rectangular grid and rx+ry <= 0.5".into());
    }
    for &v in initial {
        finite(v)?;
    }
    let mut current = initial.to_vec();
    let mut next = current.clone();
    let mut output = current.clone();
    let height = n / width;
    for _ in 0..steps {
        for row in 1..height - 1 {
            for col in 1..width - 1 {
                let i = row * width + col;
                next[i] = finite(
                    (1.0 - 2.0 * rx - 2.0 * ry) * current[i]
                        + rx * current[i - 1]
                        + rx * current[i + 1]
                        + ry * current[i - width]
                        + ry * current[i + width],
                )?;
            }
        }
        std::mem::swap(&mut current, &mut next);
        output.extend_from_slice(&current);
    }
    Ok(output)
}
