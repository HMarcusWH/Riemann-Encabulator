//! Finite weighted Gram algebra. Signed weights are allowed; positivity
//! requires additional hypotheses and is not inferred by this API.

use crate::{numeric, Error};

/// Entries of a symmetric two-vector weighted Gram matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gram2 {
    pub aa: i128,
    pub ab: i128,
    pub bb: i128,
}

impl Gram2 {
    /// The exact two-by-two determinant, if representable.
    pub fn determinant(self) -> Result<i128, Error> {
        numeric::sub(numeric::mul(self.aa, self.bb)?, numeric::square(self.ab)?)
    }
}

/// Evaluate the weighted bilinear sum over matching finite arrays.
pub fn weighted_inner_product(w: &[i64], a: &[i64], b: &[i64]) -> Result<i128, Error> {
    if w.len() != a.len() || a.len() != b.len() {
        return Err(Error::DimensionMismatch);
    }
    w.iter()
        .zip(a)
        .zip(b)
        .try_fold(0, |sum, ((&wi, &ai), &bi)| {
            let pair = numeric::mul(i128::from(ai), i128::from(bi))?;
            numeric::add(sum, numeric::mul(i128::from(wi), pair)?)
        })
}

/// Evaluate the three exact entries. This does not require nonnegative weights.
pub fn weighted_gram(w: &[i64], a: &[i64], b: &[i64]) -> Result<Gram2, Error> {
    Ok(Gram2 {
        aa: weighted_inner_product(w, a, a)?,
        ab: weighted_inner_product(w, a, b)?,
        bb: weighted_inner_product(w, b, b)?,
    })
}
