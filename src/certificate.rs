//! Exact-data verification for strict positive definiteness of a nonempty,
//! symmetric integer matrix. No factorization or witness search is performed.

use crate::{matrix::Matrix, numeric, Error};

/// The conclusion of a completed check. Inconclusive is not a refutation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Certified,
    Refuted,
    Inconclusive,
}

fn validate(a: Matrix<'_>) -> Result<(), Error> {
    if a.rows() != a.cols() {
        return Err(Error::DimensionMismatch);
    }
    if a.rows() == 0 || !a.is_symmetric() {
        return Err(Error::InvalidDomain);
    }
    Ok(())
}

/// Verify a supplied factor and positive integer shift:
/// ||A - tau I - R R^T||_F^2 < tau^2.
/// A passing check proves strict positivity of the exact input matrix.
/// A failed inequality is inconclusive; invalid data and overflow are errors.
/// The factor may have zero columns, representing the zero Gram matrix.
pub fn verify_positive_factor(
    a: Matrix<'_>,
    r: Matrix<'_>,
    tau: i64,
) -> Result<Verdict, Error> {
    validate(a)?;
    if a.rows() != r.rows() {
        return Err(Error::DimensionMismatch);
    }
    if tau <= 0 {
        return Err(Error::InvalidDomain);
    }
    let mut residual_sq = 0;
    for i in 0..a.rows() {
        let ri = r.row(i).ok_or(Error::DimensionMismatch)?;
        for j in 0..a.cols() {
            let rj = r.row(j).ok_or(Error::DimensionMismatch)?;
            let aij = i128::from(a.get(i, j).ok_or(Error::DimensionMismatch)?);
            let shift = if i == j { i128::from(tau) } else { 0 };
            let residual = numeric::sub(numeric::sub(aij, shift)?, numeric::dot(ri, rj)?)?;
            residual_sq = numeric::add(residual_sq, numeric::square(residual)?)?;
        }
    }
    Ok(if residual_sq < numeric::square(i128::from(tau))? {
        Verdict::Certified
    } else {
        Verdict::Inconclusive
    })
}

/// Refute strict positive definiteness with a supplied nonzero vector x
/// satisfying x^T A x <= 0. A positive value is inconclusive.
pub fn verify_nonpositive_witness(a: Matrix<'_>, x: &[i64]) -> Result<Verdict, Error> {
    validate(a)?;
    if x.len() != a.cols() {
        return Err(Error::DimensionMismatch);
    }
    if x.iter().all(|&xi| xi == 0) {
        return Err(Error::InvalidDomain);
    }
    Ok(if a.quadratic(x)? <= 0 {
        Verdict::Refuted
    } else {
        Verdict::Inconclusive
    })
}
