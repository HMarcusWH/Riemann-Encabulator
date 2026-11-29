//! Bounded exact arithmetic. Overflow never produces a numerical answer.

use crate::Error;

/// Checked addition in the integer accumulator domain.
pub fn add(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_add(b).ok_or(Error::Overflow)
}

/// Checked subtraction in the integer accumulator domain.
pub fn sub(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_sub(b).ok_or(Error::Overflow)
}

/// Checked multiplication in the integer accumulator domain.
pub fn mul(a: i128, b: i128) -> Result<i128, Error> {
    a.checked_mul(b).ok_or(Error::Overflow)
}

/// Checked square in the integer accumulator domain.
pub fn square(a: i128) -> Result<i128, Error> {
    mul(a, a)
}

/// Exact dot product, provided every intermediate fits in `i128`.
pub fn dot(x: &[i64], y: &[i64]) -> Result<i128, Error> {
    if x.len() != y.len() {
        return Err(Error::DimensionMismatch);
    }
    x.iter().zip(y).try_fold(0, |sum, (&a, &b)| {
        add(sum, mul(i128::from(a), i128::from(b))?)
    })
}
