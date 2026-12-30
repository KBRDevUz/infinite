//! Dense finite binary64 matrices, row-major, partial pivoting.
use super::NumericResult;
use std::fmt;

pub const MAX_DIM: usize = 128;

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}

fn finite(value: f64) -> NumericResult<f64> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err("non-finite matrix result".into())
    }
}
fn dimensions(rows: usize, cols: usize) -> NumericResult<()> {
    if (1..=MAX_DIM).contains(&rows) && (1..=MAX_DIM).contains(&cols) {
        Ok(())
    } else {
        Err("matrix dimensions must be 1..128".into())
    }
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> NumericResult<Self> {
        dimensions(rows, cols)?;
        if data.len() != rows * cols || data.iter().any(|x| !x.is_finite()) {
            return Err("matrix data length or finite-value mismatch".into());
        }
        Ok(Self { rows, cols, data })
    }
    pub fn rows(&self) -> usize {
        self.rows
    }
    pub fn cols(&self) -> usize {
        self.cols
    }
    pub fn data(&self) -> &[f64] {
        &self.data
    }
    pub fn zeros(rows: usize, cols: usize) -> NumericResult<Self> {
        dimensions(rows, cols)?;
        Self::new(rows, cols, vec![0.0; rows * cols])
    }
    pub fn identity(n: usize) -> NumericResult<Self> {
        let mut m = Self::zeros(n, n)?;
        for i in 0..n {
            m.data[i * n + i] = 1.0;
        }
        Ok(m)
    }
    pub fn diagonal(values: &[f64]) -> NumericResult<Self> {
        let mut m = Self::zeros(values.len(), values.len())?;
        for (i, &v) in values.iter().enumerate() {
            m.data[i * m.cols + i] = finite(v)?;
        }
        Ok(m)
    }
    fn index(&self, row: usize, col: usize) -> NumericResult<usize> {
        if row < self.rows && col < self.cols {
            Ok(row * self.cols + col)
        } else {
            Err("matrix index out of bounds".into())
        }
    }
    pub fn get(&self, row: usize, col: usize) -> NumericResult<f64> {
        Ok(self.data[self.index(row, col)?])
    }
    pub fn set(&self, row: usize, col: usize, value: f64) -> NumericResult<Self> {
        let i = self.index(row, col)?;
        let mut result = self.clone();
        result.data[i] = finite(value)?;
        Ok(result)
    }
    pub fn transpose(&self) -> Self {
        let mut data = vec![0.0; self.data.len()];
        for r in 0..self.rows {
            for c in 0..self.cols {
                data[c * self.rows + r] = self.data[r * self.cols + c];
            }
        }
        Self {
            rows: self.cols,
            cols: self.rows,
            data,
        }
    }
    fn zip(&self, rhs: &Self, op: impl Fn(f64, f64) -> f64) -> NumericResult<Self> {
        if (self.rows, self.cols) != (rhs.rows, rhs.cols) {
            return Err("matrix shape mismatch".into());
        }
        let data = self
            .data
            .iter()
            .zip(&rhs.data)
            .map(|(&a, &b)| finite(op(a, b)))
            .collect::<NumericResult<Vec<_>>>()?;
        Self::new(self.rows, self.cols, data)
    }
    pub fn add(&self, rhs: &Self) -> NumericResult<Self> {
        self.zip(rhs, |a, b| a + b)
    }
    pub fn sub(&self, rhs: &Self) -> NumericResult<Self> {
        self.zip(rhs, |a, b| a - b)
    }
    pub fn hadamard(&self, rhs: &Self) -> NumericResult<Self> {
        self.zip(rhs, |a, b| a * b)
    }
    pub fn scale(&self, value: f64) -> NumericResult<Self> {
        Self::new(
            self.rows,
            self.cols,
            self.data
                .iter()
                .map(|&a| finite(a * value))
                .collect::<NumericResult<Vec<_>>>()?,
        )
    }
    pub fn mul(&self, rhs: &Self) -> NumericResult<Self> {
        if self.cols != rhs.rows {
            return Err("matrix multiplication shape mismatch".into());
        }
        let mut result = Self::zeros(self.rows, rhs.cols)?;
        // Contiguous innermost access to RHS/output rows.
        for i in 0..self.rows {
            for k in 0..self.cols {
                let a = self.data[i * self.cols + k];
                for j in 0..rhs.cols {
                    let index = i * rhs.cols + j;
                    result.data[index] =
                        finite(a.mul_add(rhs.data[k * rhs.cols + j], result.data[index]))?;
                }
            }
        }
        Ok(result)
    }
    /// Each worker owns a disjoint row slice. Per-cell operation order is
    /// identical to sequential multiplication, including finite checks.
    pub fn mul_parallel(&self, rhs: &Self, workers: usize) -> NumericResult<Self> {
        if self.cols != rhs.rows {
            return Err("matrix multiplication shape mismatch".into());
        }
        if !(1..=8).contains(&workers) {
            return Err("parallel worker count must be 1..8".into());
        }
        let mut result = Self::zeros(self.rows, rhs.cols)?;
        let rows_per_worker = self.rows.div_ceil(workers);
        std::thread::scope(|scope| -> NumericResult<()> {
            let mut handles = Vec::new();
            for (chunk_index, chunk) in result
                .data
                .chunks_mut(rows_per_worker * rhs.cols)
                .enumerate()
            {
                let start = chunk_index * rows_per_worker;
                let handle = std::thread::Builder::new()
                    .spawn_scoped(scope, move || -> NumericResult<()> {
                        for (row, output) in chunk.chunks_mut(rhs.cols).enumerate() {
                            for k in 0..self.cols {
                                let a = self.data[(start + row) * self.cols + k];
                                for (j, cell) in output.iter_mut().enumerate() {
                                    *cell = finite(a.mul_add(rhs.data[k * rhs.cols + j], *cell))?;
                                }
                            }
                        }
                        Ok(())
                    })
                    .map_err(|e| format!("start matrix worker: {e}"))?;
                handles.push(handle);
            }
            for handle in handles {
                handle.join().map_err(|_| "matrix worker panicked")??;
            }
            Ok(())
        })?;
        Ok(result)
    }

    pub fn mul_vector(&self, rhs: &[f64]) -> NumericResult<Vec<f64>> {
        if rhs.len() != self.cols {
            return Err("matrix vector shape mismatch".into());
        }
        let rhs = Self::new(rhs.len(), 1, rhs.to_vec())?;
        Ok(self.mul(&rhs)?.data)
    }
    fn square(&self) -> NumericResult<usize> {
        if self.rows == self.cols {
            Ok(self.rows)
        } else {
            Err("square matrix required".into())
        }
    }
    pub fn trace(&self) -> NumericResult<f64> {
        let n = self.square()?;
        finite((0..n).map(|i| self.data[i * n + i]).sum())
    }
    pub fn norm(&self) -> NumericResult<f64> {
        finite(self.data.iter().fold(0.0_f64, |a, &b| a.hypot(b)))
    }
    pub fn sum(&self) -> NumericResult<f64> {
        finite(self.data.iter().sum())
    }
    pub fn determinant(&self) -> NumericResult<f64> {
        let n = self.square()?;
        let mut a = self.data.clone();
        let mut det = 1.0;
        for k in 0..n {
            let pivot = pivot_row(&a, n, k, k, n);
            if a[pivot * n + k] == 0.0 {
                return Ok(0.0);
            }
            if pivot != k {
                swap_rows(&mut a, n, k, pivot);
                det = -det;
            }
            let p = a[k * n + k];
            det = finite(det * p)?;
            for i in k + 1..n {
                let factor = finite(a[i * n + k] / p)?;
                for j in k + 1..n {
                    a[i * n + j] = finite((-factor).mul_add(a[k * n + j], a[i * n + j]))?;
                }
                a[i * n + k] = 0.0;
            }
        }
        Ok(det)
    }
    pub fn solve(&self, rhs: &Self) -> NumericResult<Self> {
        let n = self.square()?;
        if rhs.rows != n {
            return Err("matrix solve shape mismatch".into());
        }
        let width = n + rhs.cols;
        let mut augmented = vec![0.0; n * width];
        for row in 0..n {
            augmented[row * width..row * width + n]
                .copy_from_slice(&self.data[row * n..(row + 1) * n]);
            augmented[row * width + n..(row + 1) * width]
                .copy_from_slice(&rhs.data[row * rhs.cols..(row + 1) * rhs.cols]);
        }
        for k in 0..n {
            let pivot = pivot_row(&augmented, width, k, k, n);
            if augmented[pivot * width + k] == 0.0 {
                return Err("singular matrix".into());
            }
            swap_rows(&mut augmented, width, k, pivot);
            let value = augmented[k * width + k];
            for j in k..width {
                augmented[k * width + j] = finite(augmented[k * width + j] / value)?;
            }
            augmented[k * width + k] = 1.0;
            for i in 0..n {
                if i == k {
                    continue;
                }
                let factor = augmented[i * width + k];
                for j in k + 1..width {
                    augmented[i * width + j] = finite(
                        (-factor).mul_add(augmented[k * width + j], augmented[i * width + j]),
                    )?;
                }
                augmented[i * width + k] = 0.0;
            }
        }
        let mut result = Vec::with_capacity(n * rhs.cols);
        for row in 0..n {
            result.extend_from_slice(&augmented[row * width + n..(row + 1) * width]);
        }
        Self::new(n, rhs.cols, result)
    }
    pub fn inverse(&self) -> NumericResult<Self> {
        self.solve(&Self::identity(self.square()?)?)
    }
    pub fn rank(&self, tolerance: f64) -> NumericResult<usize> {
        if !tolerance.is_finite() || tolerance < 0.0 {
            return Err("invalid rank tolerance".into());
        }
        let mut data = self.data.clone();
        let mut rank = 0;
        for col in 0..self.cols {
            if rank == self.rows {
                break;
            }
            let pivot = pivot_row(&data, self.cols, rank, col, self.rows);
            if data[pivot * self.cols + col].abs() <= tolerance {
                continue;
            }
            swap_rows(&mut data, self.cols, rank, pivot);
            let p = data[rank * self.cols + col];
            for i in rank + 1..self.rows {
                let factor = finite(data[i * self.cols + col] / p)?;
                for j in col + 1..self.cols {
                    data[i * self.cols + j] = finite(
                        (-factor).mul_add(data[rank * self.cols + j], data[i * self.cols + j]),
                    )?;
                }
                data[i * self.cols + col] = 0.0;
            }
            rank += 1;
        }
        Ok(rank)
    }
    pub fn power(&self, mut exponent: u32) -> NumericResult<Self> {
        if exponent > 64 {
            return Err("matrix exponent must be 0..64".into());
        }
        let mut result = Self::identity(self.square()?)?;
        let mut base = self.clone();
        while exponent > 0 {
            if exponent & 1 != 0 {
                result = result.mul(&base)?;
            }
            exponent >>= 1;
            if exponent > 0 {
                base = base.mul(&base)?;
            }
        }
        Ok(result)
    }
}
fn pivot_row(data: &[f64], width: usize, start: usize, col: usize, rows: usize) -> usize {
    (start..rows)
        .max_by(|&a, &b| {
            data[a * width + col]
                .abs()
                .total_cmp(&data[b * width + col].abs())
        })
        .expect("nonempty pivot candidates")
}
fn swap_rows(data: &mut [f64], width: usize, a: usize, b: usize) {
    for i in 0..width {
        data.swap(a * width + i, b * width + i);
    }
}
impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        for r in 0..self.rows {
            if r != 0 {
                f.write_str(", ")?;
            }
            f.write_str("[")?;
            for c in 0..self.cols {
                if c != 0 {
                    f.write_str(", ")?;
                }
                write!(f, "{}", self.data[r * self.cols + c])?;
            }
            f.write_str("]")?;
        }
        f.write_str("]")
    }
}
