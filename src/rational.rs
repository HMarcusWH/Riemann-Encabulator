//! Reduced, bounded exact rational arithmetic without floating point.

use core::cmp::Ordering;

use crate::Error;

/// A fraction in lowest terms, with a positive denominator.
/// Both components are signed 64-bit integers; zero is always 0/1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rational {
    numerator: i64,
    denominator: i64,
}

impl Rational {
    pub const ZERO: Self = Self::from_integer(0);
    pub const ONE: Self = Self::from_integer(1);

    /// Construct a fraction. The denominator must be strictly positive.
    pub fn new(numerator: i64, denominator: i64) -> Result<Self, Error> {
        Self::from_wide(i128::from(numerator), i128::from(denominator))
    }

    pub const fn from_integer(numerator: i64) -> Self {
        Self {
            numerator,
            denominator: 1,
        }
    }

    pub const fn numerator(self) -> i64 {
        self.numerator
    }

    pub const fn denominator(self) -> i64 {
        self.denominator
    }

    fn from_wide(numerator: i128, denominator: i128) -> Result<Self, Error> {
        if denominator <= 0 {
            return Err(Error::InvalidDomain);
        }
        let divisor = gcd(numerator.unsigned_abs(), denominator as u128);
        // divisor is positive and no larger than the positive i128 denominator.
        let divisor = i128::try_from(divisor).map_err(|_| Error::Overflow)?;
        Ok(Self {
            numerator: i64::try_from(numerator / divisor).map_err(|_| Error::Overflow)?,
            denominator: i64::try_from(denominator / divisor).map_err(|_| Error::Overflow)?,
        })
    }

    /// Exact addition, or an error if the result is unrepresentable.
    pub fn checked_add(self, rhs: Self) -> Result<Self, Error> {
        let (a, b, c, d) = self.wide_pair(rhs);
        let numerator = a
            .checked_mul(d)
            .and_then(|left| c.checked_mul(b).and_then(|right| left.checked_add(right)))
            .ok_or(Error::Overflow)?;
        Self::from_wide(numerator, b.checked_mul(d).ok_or(Error::Overflow)?)
    }

    /// Exact subtraction without first negating the other stored numerator.
    pub fn checked_sub(self, rhs: Self) -> Result<Self, Error> {
        let (a, b, c, d) = self.wide_pair(rhs);
        let numerator = a
            .checked_mul(d)
            .and_then(|left| c.checked_mul(b).and_then(|right| left.checked_sub(right)))
            .ok_or(Error::Overflow)?;
        Self::from_wide(numerator, b.checked_mul(d).ok_or(Error::Overflow)?)
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, Error> {
        let (a, b, c, d) = self.wide_pair(rhs);
        Self::from_wide(
            a.checked_mul(c).ok_or(Error::Overflow)?,
            b.checked_mul(d).ok_or(Error::Overflow)?,
        )
    }

    /// Divide by a nonzero rational value.
    pub fn checked_div(self, rhs: Self) -> Result<Self, Error> {
        if rhs == Self::ZERO {
            return Err(Error::InvalidDomain);
        }
        let (a, b, c, d) = self.wide_pair(rhs);
        let numerator = a.checked_mul(d).ok_or(Error::Overflow)?;
        let denominator = b.checked_mul(c).ok_or(Error::Overflow)?;
        if denominator < 0 {
            Self::from_wide(
                numerator.checked_neg().ok_or(Error::Overflow)?,
                denominator.checked_neg().ok_or(Error::Overflow)?,
            )
        } else {
            Self::from_wide(numerator, denominator)
        }
    }

    pub fn checked_neg(self) -> Result<Self, Error> {
        Ok(Self {
            numerator: self.numerator.checked_neg().ok_or(Error::Overflow)?,
            denominator: self.denominator,
        })
    }

    fn wide_pair(self, rhs: Self) -> (i128, i128, i128, i128) {
        (
            i128::from(self.numerator),
            i128::from(self.denominator),
            i128::from(rhs.numerator),
            i128::from(rhs.denominator),
        )
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> Ordering {
        let (a, b, c, d) = self.wide_pair(*other);
        // Products of two i64 values fit exactly in i128.
        (a * d).cmp(&(c * b))
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl core::fmt::Display for Rational {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}/{}", self.numerator, self.denominator)
    }
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a
}
