//! Basic finite algebraic sums, not sampled continuous-integral estimates.

use crate::{numeric, Error};

/// Weighted sum of squares. Signed weights can give a negative answer.
pub fn weighted_square_sum(w: &[i64], x: &[i64]) -> Result<i128, Error> {
    crate::gram::weighted_inner_product(w, x, x)
}

/// Sum of w_i times max(x_i, 0)^2 over matching integer arrays.
/// Signed weights are allowed, so this quantity is not necessarily nonnegative.
pub fn weighted_positive_square_sum(w: &[i64], x: &[i64]) -> Result<i128, Error> {
    if w.len() != x.len() {
        return Err(Error::DimensionMismatch);
    }
    w.iter().zip(x).try_fold(0, |sum, (&wi, &xi)| {
        let positive = i128::from(xi.max(0));
        numeric::add(
            sum,
            numeric::mul(i128::from(wi), numeric::square(positive)?)?,
        )
    })
}
