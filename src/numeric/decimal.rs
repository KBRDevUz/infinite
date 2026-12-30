//! Exact base-10 fixed-scale arithmetic with canonical representation.
//! Division and rounding explicitly request a scale and use ties-to-even.
use super::{bigint::BigInt, NumericResult};
use std::{cmp::Ordering, fmt};

pub const MAX_SCALE: usize = 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decimal {
    coefficient: BigInt,
    scale: usize,
}

impl Decimal {
    fn new(mut coefficient: BigInt, mut scale: usize) -> NumericResult<Self> {
        if coefficient.is_zero() {
            return Ok(Self {
                coefficient,
                scale: 0,
            });
        }
        // Normalize before applying the scale cap, without changing the value.
        let text = coefficient.to_string();
        let zeros = text
            .bytes()
            .rev()
            .take_while(|&b| b == b'0')
            .count()
            .min(scale);
        if zeros > 0 {
            coefficient = BigInt::parse(&text[..text.len() - zeros])?;
            scale -= zeros;
        }
        if scale > MAX_SCALE {
            return Err("decimal scale limit exceeded".into());
        }
        Ok(Self { coefficient, scale })
    }

    pub fn parse(text: &str) -> NumericResult<Self> {
        let (sign, body) = if let Some(s) = text.strip_prefix('-') {
            ("-", s)
        } else if let Some(s) = text.strip_prefix('+') {
            ("", s)
        } else {
            ("", text)
        };
        let (whole, fraction) = body.split_once('.').unwrap_or((body, ""));
        if whole.is_empty()
            || !whole.bytes().all(|b| b.is_ascii_digit())
            || !fraction.bytes().all(|b| b.is_ascii_digit())
            || fraction.len() > MAX_SCALE
        {
            return Err("invalid decimal or scale limit exceeded".into());
        }
        let coefficient = BigInt::parse(&format!("{sign}{whole}{fraction}"))?;
        Self::new(coefficient, fraction.len())
    }

    pub fn from_bigint(value: BigInt) -> Self {
        Self {
            coefficient: value,
            scale: 0,
        }
    }
    pub fn coefficient(&self) -> &BigInt {
        &self.coefficient
    }
    pub fn scale(&self) -> usize {
        self.scale
    }
    pub fn neg(&self) -> Self {
        Self {
            coefficient: self.coefficient.neg(),
            scale: self.scale,
        }
    }
    pub fn abs(&self) -> Self {
        Self {
            coefficient: self.coefficient.abs(),
            scale: self.scale,
        }
    }
    pub fn is_zero(&self) -> bool {
        self.coefficient.is_zero()
    }

    pub fn add(&self, rhs: &Self) -> NumericResult<Self> {
        let scale = self.scale.max(rhs.scale);
        let left = self.coefficient.times_pow10(scale - self.scale)?;
        let right = rhs.coefficient.times_pow10(scale - rhs.scale)?;
        Self::new(left.add(&right)?, scale)
    }
    pub fn sub(&self, rhs: &Self) -> NumericResult<Self> {
        self.add(&rhs.neg())
    }
    pub fn mul(&self, rhs: &Self) -> NumericResult<Self> {
        Self::new(
            self.coefficient.mul(&rhs.coefficient)?,
            self.scale + rhs.scale,
        )
    }

    pub fn div(&self, rhs: &Self, scale: usize) -> NumericResult<Self> {
        if scale > MAX_SCALE {
            return Err("decimal scale limit exceeded".into());
        }
        if rhs.is_zero() {
            return Err("division by zero".into());
        }
        let left_scale = scale + rhs.scale;
        let (numerator, denominator) = if left_scale >= self.scale {
            (
                self.coefficient.times_pow10(left_scale - self.scale)?,
                rhs.coefficient.clone(),
            )
        } else {
            (
                self.coefficient.clone(),
                rhs.coefficient.times_pow10(self.scale - left_scale)?,
            )
        };
        let (mut q, r) = numerator.div_rem(&denominator)?;
        let r = r.abs();
        let d = denominator.abs();
        let comparison = r.cmp(&d.sub(&r)?);
        if comparison == Ordering::Greater || (comparison == Ordering::Equal && q.is_odd()) {
            let adjust = if numerator.is_negative() != denominator.is_negative() {
                -1
            } else {
                1
            };
            q = q.add(&BigInt::from_i64(adjust))?;
        }
        Self::new(q, scale)
    }
    pub fn round(&self, scale: usize) -> NumericResult<Self> {
        self.div(&Self::from_bigint(BigInt::one()), scale)
    }
    pub fn trunc(&self) -> NumericResult<BigInt> {
        let denominator = BigInt::one().times_pow10(self.scale)?;
        Ok(self.coefficient.div_rem(&denominator)?.0)
    }
}
impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.coefficient.is_negative() != other.coefficient.is_negative() {
            return if self.coefficient.is_negative() {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        if self.is_zero() || other.is_zero() {
            return self.coefficient.cmp(&other.coefficient);
        }
        let scale = self.scale.max(other.scale);
        let mut a = self.coefficient.abs().to_string();
        let mut b = other.coefficient.abs().to_string();
        a.push_str(&"0".repeat(scale - self.scale));
        b.push_str(&"0".repeat(scale - other.scale));
        let result = a.len().cmp(&b.len()).then_with(|| a.cmp(&b));
        if self.coefficient.is_negative() {
            result.reverse()
        } else {
            result
        }
    }
}
impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = self.coefficient.abs().to_string();
        if self.coefficient.is_negative() {
            f.write_str("-")?;
        }
        if self.scale == 0 {
            return f.write_str(&value);
        }
        if self.scale >= value.len() {
            write!(f, "0.{}{value}", "0".repeat(self.scale - value.len()))
        } else {
            let index = value.len() - self.scale;
            write!(f, "{}.{}", &value[..index], &value[index..])
        }
    }
}
