//! Canonical bounded exact rational numbers. Denominators are strictly
//! positive. Cross-cancellation reduces intermediate magnitude.
use super::{bigint::BigInt, decimal::Decimal, NumericResult};
use std::{cmp::Ordering, fmt};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rational {
    numerator: BigInt,
    denominator: BigInt,
}

fn quotient(a: &BigInt, b: &BigInt) -> NumericResult<BigInt> {
    Ok(a.div_rem(b)?.0)
}

impl Rational {
    pub fn new(mut numerator: BigInt, mut denominator: BigInt) -> NumericResult<Self> {
        if denominator.is_zero() {
            return Err("zero rational denominator".into());
        }
        if denominator.is_negative() {
            numerator = numerator.neg();
            denominator = denominator.neg();
        }
        if numerator.is_zero() {
            return Ok(Self::from_bigint(BigInt::zero()));
        }
        let gcd = numerator.gcd(&denominator)?;
        Ok(Self {
            numerator: quotient(&numerator, &gcd)?,
            denominator: quotient(&denominator, &gcd)?,
        })
    }
    pub fn from_bigint(value: BigInt) -> Self {
        Self {
            numerator: value,
            denominator: BigInt::one(),
        }
    }
    pub fn from_decimal(value: &Decimal) -> NumericResult<Self> {
        Self::new(
            value.coefficient().clone(),
            BigInt::one().times_pow10(value.scale())?,
        )
    }
    pub fn parse(s: &str) -> NumericResult<Self> {
        if let Some((a, b)) = s.split_once('/') {
            Self::new(BigInt::parse(a)?, BigInt::parse(b)?)
        } else {
            Ok(Self::from_bigint(BigInt::parse(s)?))
        }
    }
    pub fn numerator(&self) -> &BigInt {
        &self.numerator
    }
    pub fn denominator(&self) -> &BigInt {
        &self.denominator
    }
    pub fn is_zero(&self) -> bool {
        self.numerator.is_zero()
    }
    pub fn is_integer(&self) -> bool {
        self.denominator == BigInt::one()
    }
    pub fn abs(&self) -> Self {
        Self {
            numerator: self.numerator.abs(),
            denominator: self.denominator.clone(),
        }
    }
    pub fn neg(&self) -> Self {
        Self {
            numerator: self.numerator.neg(),
            denominator: self.denominator.clone(),
        }
    }
    pub fn add(&self, rhs: &Self) -> NumericResult<Self> {
        let gcd = self.denominator.gcd(&rhs.denominator)?;
        let l = quotient(&self.denominator, &gcd)?;
        let r = quotient(&rhs.denominator, &gcd)?;
        let n = self.numerator.mul(&r)?.add(&rhs.numerator.mul(&l)?)?;
        // Avoid multiplying the common part before reduction.
        let reduction = n.gcd(&gcd)?;
        let n = quotient(&n, &reduction)?;
        let d = l.mul(&quotient(&rhs.denominator, &reduction)?)?;
        Self::new(n, d)
    }
    pub fn sub(&self, rhs: &Self) -> NumericResult<Self> {
        self.add(&rhs.neg())
    }
    pub fn mul(&self, rhs: &Self) -> NumericResult<Self> {
        let a = self.numerator.gcd(&rhs.denominator)?;
        let b = rhs.numerator.gcd(&self.denominator)?;
        Self::new(
            quotient(&self.numerator, &a)?.mul(&quotient(&rhs.numerator, &b)?)?,
            quotient(&self.denominator, &b)?.mul(&quotient(&rhs.denominator, &a)?)?,
        )
    }
    pub fn reciprocal(&self) -> NumericResult<Self> {
        Self::new(self.denominator.clone(), self.numerator.clone())
    }
    pub fn div(&self, rhs: &Self) -> NumericResult<Self> {
        self.mul(&rhs.reciprocal()?)
    }
    pub fn pow(&self, exponent: i64) -> NumericResult<Self> {
        if exponent.unsigned_abs() > 4096 {
            return Err("rational exponent limit exceeded".into());
        }
        let base = if exponent < 0 {
            self.reciprocal()?
        } else {
            self.clone()
        };
        let magnitude = exponent.unsigned_abs() as u32;
        Self::new(
            base.numerator.pow(magnitude)?,
            base.denominator.pow(magnitude)?,
        )
    }
    pub fn trunc(&self) -> NumericResult<BigInt> {
        quotient(&self.numerator, &self.denominator)
    }
    pub fn floor(&self) -> NumericResult<BigInt> {
        let (q, r) = self.numerator.div_rem(&self.denominator)?;
        if self.numerator.is_negative() && !r.is_zero() {
            q.sub(&BigInt::one())
        } else {
            Ok(q)
        }
    }
    pub fn ceil(&self) -> NumericResult<BigInt> {
        let (q, r) = self.numerator.div_rem(&self.denominator)?;
        if !self.numerator.is_negative() && !r.is_zero() {
            q.add(&BigInt::one())
        } else {
            Ok(q)
        }
    }
    pub fn to_decimal(&self, scale: usize) -> NumericResult<Decimal> {
        Decimal::from_bigint(self.numerator.clone())
            .div(&Decimal::from_bigint(self.denominator.clone()), scale)
    }
    /// Continued-fraction comparison, avoiding unbounded cross products.
    pub fn compare(&self, rhs: &Self) -> NumericResult<Ordering> {
        let negative = self.numerator.is_negative();
        if negative != rhs.numerator.is_negative() {
            return Ok(if negative {
                Ordering::Less
            } else {
                Ordering::Greater
            });
        }
        let (mut a, mut b) = (self.numerator.abs(), self.denominator.clone());
        let (mut c, mut d) = (rhs.numerator.abs(), rhs.denominator.clone());
        let mut reverse = negative;
        loop {
            let (q, r) = a.div_rem(&b)?;
            let (s, t) = c.div_rem(&d)?;
            let order = q.cmp(&s);
            let order = if order != Ordering::Equal {
                Some(order)
            } else {
                match (r.is_zero(), t.is_zero()) {
                    (true, true) => Some(Ordering::Equal),
                    (true, false) => Some(Ordering::Less),
                    (false, true) => Some(Ordering::Greater),
                    _ => None,
                }
            };
            if let Some(order) = order {
                return Ok(if reverse { order.reverse() } else { order });
            }
            (a, b) = (b, r);
            (c, d) = (d, t);
            reverse = !reverse;
        }
    }
}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.numerator, self.denominator)
    }
}
