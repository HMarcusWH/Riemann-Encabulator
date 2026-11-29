//! Exact equality checks on supplied finite rational matrices.
//! No solve, inverse, rank computation or canonical solution selection.
use crate::{matrix::RationalMatrix, rational::Rational, Error};

/// Check the supplied identity A X = B for compatible rectangular matrices.
/// False rejects only the supplied candidate, not existence of another solution.
/// No early return on inequality: every entry is evaluated with checked arithmetic.
pub fn check_response(
    a: RationalMatrix<'_>,
    b: RationalMatrix<'_>,
    x: RationalMatrix<'_>,
) -> Result<bool, Error> {
    if a.cols() != x.rows() || b.rows() != a.rows() || b.cols() != x.cols() {
        return Err(Error::DimensionMismatch);
    }
    if b.rows() == 0 || b.cols() == 0 {
        return Ok(true);
    }
    let mut equal = true;
    for i in 0..b.rows() {
        for j in 0..b.cols() {
            let mut sum = Rational::ZERO;
            for k in 0..a.cols() {
                let left = a.get(i, k).ok_or(Error::DimensionMismatch)?;
                let right = x.get(k, j).ok_or(Error::DimensionMismatch)?;
                sum = sum.checked_add(left.checked_mul(right)?)?;
            }
            equal &= sum == b.get(i, j).ok_or(Error::DimensionMismatch)?;
        }
    }
    Ok(equal)
}

/// Check the supplied algebraic identities A X = B and S = D - B^T X.
/// A, D, and S must be exactly symmetric square matrices. With A n-by-n,
/// D and S p-by-p, B and X must be n-by-p. Empty blocks are permitted.
/// True verifies the identities only; it does not assert positivity, invertibility,
/// uniqueness of X, or orthogonality to the kernel of A.
/// Every entry of both equalities is evaluated, even after finding an inequality.
pub fn check_schur_complement(
    a: RationalMatrix<'_>,
    b: RationalMatrix<'_>,
    d: RationalMatrix<'_>,
    x: RationalMatrix<'_>,
    s: RationalMatrix<'_>,
) -> Result<bool, Error> {
    let (n, p) = (a.rows(), d.rows());
    if a.cols() != n
        || d.cols() != p
        || s.rows() != p
        || s.cols() != p
        || b.rows() != n
        || b.cols() != p
        || x.rows() != n
        || x.cols() != p
    {
        return Err(Error::DimensionMismatch);
    }
    if !a.is_symmetric() || !d.is_symmetric() || !s.is_symmetric() {
        return Err(Error::InvalidDomain);
    }
    let mut equal = check_response(a, b, x)?;
    for i in 0..p {
        for j in 0..p {
            let mut sum = Rational::ZERO;
            for k in 0..n {
                let left = b.get(k, i).ok_or(Error::DimensionMismatch)?;
                let right = x.get(k, j).ok_or(Error::DimensionMismatch)?;
                sum = sum.checked_add(left.checked_mul(right)?)?;
            }
            let value = d
                .get(i, j)
                .ok_or(Error::DimensionMismatch)?
                .checked_sub(sum)?;
            equal &= value == s.get(i, j).ok_or(Error::DimensionMismatch)?;
        }
    }
    Ok(equal)
}
