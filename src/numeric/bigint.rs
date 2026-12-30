//! Bounded signed arbitrary-precision integers, base 10^9 limbs.
use super::NumericResult;
use std::{cmp::Ordering, fmt};

const BASE: u64 = 1_000_000_000;
pub const MAX_DIGITS: usize = 4096;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BigInt {
    negative: bool,
    limbs: Vec<u32>,
}

impl BigInt {
    pub fn zero() -> Self {
        Self::default()
    }
    pub fn one() -> Self {
        Self {
            negative: false,
            limbs: vec![1],
        }
    }
    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }
    pub fn is_negative(&self) -> bool {
        self.negative
    }
    pub fn is_odd(&self) -> bool {
        self.limbs.first().is_some_and(|v| v & 1 != 0)
    }

    pub fn digits(&self) -> usize {
        self.limbs.last().map_or(1, |last| {
            (self.limbs.len() - 1) * 9 + last.to_string().len()
        })
    }

    pub fn parse(text: &str) -> NumericResult<Self> {
        let (negative, digits) = if let Some(s) = text.strip_prefix('-') {
            (true, s)
        } else if let Some(s) = text.strip_prefix('+') {
            (false, s)
        } else {
            (false, text)
        };
        if digits.is_empty()
            || digits.len() > MAX_DIGITS
            || !digits.bytes().all(|b| b.is_ascii_digit())
        {
            return Err("invalid integer or digit limit exceeded".into());
        }
        let limbs = digits
            .as_bytes()
            .rchunks(9)
            .map(|chunk| chunk.iter().fold(0u32, |n, b| n * 10 + u32::from(b - b'0')))
            .collect();
        Self::new(negative, limbs)
    }

    pub fn from_i64(value: i64) -> Self {
        let mut magnitude = value.unsigned_abs();
        let mut limbs = Vec::new();
        while magnitude != 0 {
            limbs.push((magnitude % BASE) as u32);
            magnitude /= BASE;
        }
        Self {
            negative: value < 0,
            limbs,
        }
    }

    pub fn to_i64(&self) -> NumericResult<i64> {
        self.to_string()
            .parse()
            .map_err(|_| "integer out of i64 range".into())
    }

    fn new(negative: bool, mut limbs: Vec<u32>) -> NumericResult<Self> {
        trim(&mut limbs);
        let value = Self {
            negative: negative && !limbs.is_empty(),
            limbs,
        };
        if value.digits() > MAX_DIGITS {
            Err("bigint digit limit exceeded".into())
        } else {
            Ok(value)
        }
    }

    pub fn abs(&self) -> Self {
        Self {
            negative: false,
            limbs: self.limbs.clone(),
        }
    }

    pub fn neg(&self) -> Self {
        Self {
            negative: !self.negative && !self.is_zero(),
            limbs: self.limbs.clone(),
        }
    }

    pub fn add(&self, rhs: &Self) -> NumericResult<Self> {
        if self.negative == rhs.negative {
            Self::new(self.negative, add_mag(&self.limbs, &rhs.limbs))
        } else {
            match cmp_mag(&self.limbs, &rhs.limbs) {
                Ordering::Equal => Ok(Self::zero()),
                Ordering::Greater => Self::new(self.negative, sub_mag(&self.limbs, &rhs.limbs)),
                Ordering::Less => Self::new(rhs.negative, sub_mag(&rhs.limbs, &self.limbs)),
            }
        }
    }

    pub fn sub(&self, rhs: &Self) -> NumericResult<Self> {
        self.add(&rhs.neg())
    }

    pub fn mul(&self, rhs: &Self) -> NumericResult<Self> {
        if self.is_zero() || rhs.is_zero() {
            return Ok(Self::zero());
        }
        if self.digits() + rhs.digits() - 1 > MAX_DIGITS {
            return Err("bigint digit limit exceeded".into());
        }
        let mut product = vec![0u32; self.limbs.len() + rhs.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in rhs.limbs.iter().enumerate() {
                let n = u64::from(product[i + j]) + u64::from(a) * u64::from(b) + carry;
                product[i + j] = (n % BASE) as u32;
                carry = n / BASE;
            }
            product[i + rhs.limbs.len()] = carry as u32;
        }
        Self::new(self.negative != rhs.negative, product)
    }

    pub fn div_rem(&self, rhs: &Self) -> NumericResult<(Self, Self)> {
        if rhs.is_zero() {
            return Err("division by zero".into());
        }
        let (quotient, remainder) = div_mag(&self.limbs, &rhs.limbs);
        Ok((
            Self::new(self.negative != rhs.negative, quotient)?,
            Self::new(self.negative, remainder)?,
        ))
    }

    pub fn gcd(&self, rhs: &Self) -> NumericResult<Self> {
        let (mut a, mut b) = (self.abs(), rhs.abs());
        while !b.is_zero() {
            let (_, r) = a.div_rem(&b)?;
            (a, b) = (b, r);
        }
        Ok(a)
    }

    pub fn pow(&self, mut exponent: u32) -> NumericResult<Self> {
        if exponent > MAX_DIGITS as u32 {
            return Err("bigint exponent limit exceeded".into());
        }
        let mut result = Self::one();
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

    pub fn times_pow10(&self, exponent: usize) -> NumericResult<Self> {
        if self.is_zero() {
            return Ok(Self::zero());
        }
        if exponent > MAX_DIGITS || self.digits() + exponent > MAX_DIGITS {
            return Err("bigint digit limit exceeded".into());
        }
        let mut limbs = vec![0; exponent / 9];
        limbs.extend(mul_small(&self.limbs, 10u32.pow((exponent % 9) as u32)));
        Self::new(self.negative, limbs)
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.negative, other.negative) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (true, true) => cmp_mag(&other.limbs, &self.limbs),
            (false, false) => cmp_mag(&self.limbs, &other.limbs),
        }
    }
}
impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl fmt::Display for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.negative {
            f.write_str("-")?;
        }
        let mut values = self.limbs.iter().rev();
        if let Some(first) = values.next() {
            write!(f, "{first}")?;
            for limb in values {
                write!(f, "{limb:09}")?;
            }
            Ok(())
        } else {
            f.write_str("0")
        }
    }
}
fn trim(v: &mut Vec<u32>) {
    while v.last() == Some(&0) {
        v.pop();
    }
}
fn cmp_mag(a: &[u32], b: &[u32]) -> Ordering {
    a.len()
        .cmp(&b.len())
        .then_with(|| a.iter().rev().cmp(b.iter().rev()))
}
fn add_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut result = Vec::new();
    let mut carry = 0u64;
    for i in 0..a.len().max(b.len()) {
        let n = u64::from(*a.get(i).unwrap_or(&0)) + u64::from(*b.get(i).unwrap_or(&0)) + carry;
        result.push((n % BASE) as u32);
        carry = n / BASE;
    }
    if carry != 0 {
        result.push(carry as u32);
    }
    result
}
fn sub_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut result = Vec::with_capacity(a.len());
    let mut borrow = 0i64;
    for (i, &v) in a.iter().enumerate() {
        let mut d = i64::from(v) - i64::from(*b.get(i).unwrap_or(&0)) - borrow;
        borrow = 0;
        if d < 0 {
            d += BASE as i64;
            borrow = 1;
        }
        result.push(d as u32);
    }
    debug_assert_eq!(borrow, 0);
    trim(&mut result);
    result
}
fn mul_small(a: &[u32], multiplier: u32) -> Vec<u32> {
    if multiplier == 0 {
        return Vec::new();
    }
    let mut result = Vec::with_capacity(a.len() + 1);
    let mut carry = 0u64;
    for &v in a {
        let n = u64::from(v) * u64::from(multiplier) + carry;
        result.push((n % BASE) as u32);
        carry = n / BASE;
    }
    if carry != 0 {
        result.push(carry as u32);
    }
    result
}
fn div_mag(a: &[u32], b: &[u32]) -> (Vec<u32>, Vec<u32>) {
    if cmp_mag(a, b) == Ordering::Less {
        return (Vec::new(), a.to_vec());
    }
    if b.len() == 1 {
        let mut q = vec![0; a.len()];
        let divisor = u64::from(b[0]);
        let mut rem = 0u64;
        for i in (0..a.len()).rev() {
            let n = rem * BASE + u64::from(a[i]);
            q[i] = (n / divisor) as u32;
            rem = n % divisor;
        }
        trim(&mut q);
        return (
            q,
            if rem == 0 {
                Vec::new()
            } else {
                vec![rem as u32]
            },
        );
    }
    let mut q = vec![0; a.len()];
    let mut rem = Vec::new();
    for i in (0..a.len()).rev() {
        rem.insert(0, a[i]);
        trim(&mut rem);
        if cmp_mag(&rem, b) == Ordering::Less {
            continue;
        }
        let (mut low, mut high) = (1, BASE as u32 - 1);
        let mut digit = 0;
        while low <= high {
            let mid = low + (high - low) / 2;
            if cmp_mag(&mul_small(b, mid), &rem) == Ordering::Greater {
                high = mid - 1;
            } else {
                digit = mid;
                low = mid + 1;
            }
        }
        q[i] = digit;
        rem = sub_mag(&rem, &mul_small(b, digit));
    }
    trim(&mut q);
    (q, rem)
}
