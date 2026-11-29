//! Closed real intervals with bounded exact rational endpoints.
//! This module does not implement floating-point rounding or matrix certificates.

use crate::{rational::Rational, Error};

/// An ordered pair of exact endpoints representing a closed real interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interval {
    lower: Rational,
    upper: Rational,
}

impl Interval {
    pub fn new(lower: Rational, upper: Rational) -> Result<Self, Error> {
        if lower > upper {
            return Err(Error::InvalidDomain);
        }
        Ok(Self { lower, upper })
    }

    pub const fn point(value: Rational) -> Self {
        Self {
            lower: value,
            upper: value,
        }
    }

    pub const fn lower(self) -> Rational {
        self.lower
    }

    pub const fn upper(self) -> Rational {
        self.upper
    }

    /// Test containment of an exactly represented rational value.
    pub fn contains(self, value: Rational) -> bool {
        self.lower <= value && value <= self.upper
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, Error> {
        Self::new(
            self.lower.checked_add(rhs.lower)?,
            self.upper.checked_add(rhs.upper)?,
        )
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, Error> {
        Self::new(
            self.lower.checked_sub(rhs.upper)?,
            self.upper.checked_sub(rhs.lower)?,
        )
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, Error> {
        let a = self.lower.checked_mul(rhs.lower)?;
        let b = self.lower.checked_mul(rhs.upper)?;
        let c = self.upper.checked_mul(rhs.lower)?;
        let d = self.upper.checked_mul(rhs.upper)?;
        Self::new(a.min(b).min(c).min(d), a.max(b).max(c).max(d))
    }

    /// Division is undefined in this representation if rhs contains zero.
    pub fn checked_div(self, rhs: Self) -> Result<Self, Error> {
        if rhs.contains(Rational::ZERO) {
            return Err(Error::InvalidDomain);
        }
        let reciprocal = Self::new(
            Rational::ONE.checked_div(rhs.upper)?,
            Rational::ONE.checked_div(rhs.lower)?,
        )?;
        self.checked_mul(reciprocal)
    }
}
