//! Basic finite algebraic sums, not sampled continuous-integral estimates.

use crate::{numeric, rational::Rational, Error};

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

/// Exact rational weighted sum of squares; signed weights are permitted.
pub fn rational_weighted_square_sum(w: &[Rational], x: &[Rational]) -> Result<Rational, Error> {
    crate::gram::rational_weighted_inner_product(w, x, x)
}

/// Exact rational weighted positive-part square sum, not a continuous integral.
pub fn rational_weighted_positive_square_sum(
    w: &[Rational],
    x: &[Rational],
) -> Result<Rational, Error> {
    if w.len() != x.len() {
        return Err(Error::DimensionMismatch);
    }
    w.iter().zip(x).try_fold(Rational::ZERO, |sum, (&wi, &xi)| {
        let p = xi.max(Rational::ZERO);
        sum.checked_add(wi.checked_mul(p.checked_mul(p)?)?)
    })
}

/// Evaluate the expansion E(a) + c^2 E(b) + 2c G(a,b) for signed weights.
/// The returned value is exactly E(a+c*b) on success; no vector is allocated.
/// All three Gram entries and expansion intermediates must be representable.
/// For matching empty inputs return zero without evaluating the coefficient.
pub fn rational_signed_energy(
    w: &[Rational],
    a: &[Rational],
    b: &[Rational],
    c: Rational,
) -> Result<Rational, Error> {
    if w.len() != a.len() || a.len() != b.len() {
        return Err(Error::DimensionMismatch);
    }
    if w.is_empty() {
        return Ok(Rational::ZERO);
    }
    let g = crate::gram::rational_weighted_gram(w, a, b)?;
    let c_squared = c.checked_mul(c)?;
    let cross = Rational::from_integer(2)
        .checked_mul(c)?
        .checked_mul(g.ab)?;
    g.aa.checked_add(c_squared.checked_mul(g.bb)?)?
        .checked_add(cross)
}
