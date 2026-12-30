//! Finite binary64 complex numbers. Principal branches for log and sqrt.
use super::NumericResult;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Complex {
    re: f64,
    im: f64,
}

impl Complex {
    pub fn new(re: f64, im: f64) -> NumericResult<Self> {
        if re.is_finite() && im.is_finite() {
            Ok(Self { re, im })
        } else {
            Err("non-finite complex component".into())
        }
    }
    pub fn real(self) -> f64 {
        self.re
    }
    pub fn imag(self) -> f64 {
        self.im
    }
    pub fn zero() -> Self {
        Self { re: 0.0, im: 0.0 }
    }
    pub fn one() -> Self {
        Self { re: 1.0, im: 0.0 }
    }
    pub fn is_zero(self) -> bool {
        self.re == 0.0 && self.im == 0.0
    }
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    pub fn arg(self) -> NumericResult<f64> {
        if self.is_zero() {
            Err("argument of zero complex number".into())
        } else {
            Ok(self.im.atan2(self.re))
        }
    }
    pub fn conjugate(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }
    pub fn negated(self) -> Self {
        Self {
            re: -self.re,
            im: -self.im,
        }
    }
    pub fn plus(self, rhs: Self) -> NumericResult<Self> {
        Self::new(self.re + rhs.re, self.im + rhs.im)
    }
    pub fn minus(self, rhs: Self) -> NumericResult<Self> {
        Self::new(self.re - rhs.re, self.im - rhs.im)
    }
    pub fn times(self, rhs: Self) -> NumericResult<Self> {
        Self::new(
            self.re * rhs.re - self.im * rhs.im,
            self.re * rhs.im + self.im * rhs.re,
        )
    }
    pub fn scale(self, k: f64) -> NumericResult<Self> {
        Self::new(self.re * k, self.im * k)
    }
    pub fn over(self, rhs: Self) -> NumericResult<Self> {
        let scale = rhs.re.abs().max(rhs.im.abs());
        if scale == 0.0 {
            return Err("complex division by zero".into());
        }
        // Scale denominator to avoid squaring large/small components.
        let (c, d) = (rhs.re / scale, rhs.im / scale);
        let den = c * c + d * d;
        let (a, b) = (self.re / scale, self.im / scale);
        Self::new((a * c + b * d) / den, (b * c - a * d) / den)
    }
    pub fn reciprocal(self) -> NumericResult<Self> {
        Self::one().over(self)
    }
    pub fn polar(radius: f64, angle: f64) -> NumericResult<Self> {
        if !radius.is_finite() || radius < 0.0 || !angle.is_finite() {
            return Err("invalid polar coordinates".into());
        }
        Self::new(radius * angle.cos(), radius * angle.sin())
    }
    pub fn exp(self) -> NumericResult<Self> {
        Self::polar(self.re.exp(), self.im)
    }
    pub fn log(self) -> NumericResult<Self> {
        let scale = self.re.abs().max(self.im.abs());
        if scale == 0.0 {
            return Err("complex logarithm of zero".into());
        }
        Self::new(
            scale.ln() + (self.re / scale).hypot(self.im / scale).ln(),
            self.arg()?,
        )
    }
    pub fn sqrt(self) -> NumericResult<Self> {
        if self.is_zero() {
            return Self::new(0.0, self.im);
        }
        let scale = self.re.abs().max(self.im.abs());
        let t = scale.sqrt()
            * (((self.re / scale).hypot(self.im / scale) + self.re.abs() / scale) * 0.5).sqrt();
        if self.re >= 0.0 {
            Self::new(t, self.im / (2.0 * t))
        } else {
            Self::new(self.im.abs() / (2.0 * t), t.copysign(self.im))
        }
    }
    pub fn sin(self) -> NumericResult<Self> {
        Self::new(
            self.re.sin() * self.im.cosh(),
            self.re.cos() * self.im.sinh(),
        )
    }
    pub fn cos(self) -> NumericResult<Self> {
        Self::new(
            self.re.cos() * self.im.cosh(),
            -self.re.sin() * self.im.sinh(),
        )
    }
    pub fn tan(self) -> NumericResult<Self> {
        self.sin()?.over(self.cos()?)
    }
    pub fn pow_int(self, exponent: i64) -> NumericResult<Self> {
        if exponent.unsigned_abs() > 4096 {
            return Err("complex exponent limit exceeded".into());
        }
        let mut power = exponent.unsigned_abs();
        let mut base = if exponent < 0 {
            self.reciprocal()?
        } else {
            self
        };
        let mut result = Self::one();
        while power > 0 {
            if power & 1 != 0 {
                result = result.times(base)?;
            }
            power >>= 1;
            if power > 0 {
                base = base.times(base)?;
            }
        }
        Ok(result)
    }
}
impl fmt::Display for Complex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{}{}i",
            self.re,
            if self.im.is_sign_negative() { "" } else { "+" },
            self.im
        )
    }
}
