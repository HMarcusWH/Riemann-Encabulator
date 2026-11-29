//! Exact algebraic polynomial constraints and coefficient-space coordinates.
//!
//! No approximation solver, orthogonality assumption, or analytic limit claim.

use crate::{matrix::RationalMatrix, polynomial, rational::Rational, Error};

/// Check exact derivative-value constraints, including endpoint conditions.
/// The points, orders and expected values must have equal lengths. Order zero
/// denotes evaluation. An empty constraint set is satisfied. Every constraint
/// is evaluated; arithmetic failure is an error, not `false`.
pub fn check_polynomial_constraints(
    coefficients: &[Rational],
    points: &[Rational],
    orders: &[usize],
    expected: &[Rational],
) -> Result<bool, Error> {
    if points.len() != orders.len() || points.len() != expected.len() {
        return Err(Error::DimensionMismatch);
    }
    let mut satisfied = true;
    for ((&x, &order), &value) in points.iter().zip(orders).zip(expected) {
        satisfied &= polynomial::evaluate_derivative(coefficients, order, x)? == value;
    }
    Ok(satisfied)
}

/// Squared Euclidean norm of the monomial coefficient image B*c.
/// B has one row per ascending monomial coefficient and one column per
/// coordinate. The logical view may be transposed. This evaluates c^T B^T B c,
/// not the Euclidean norm of c or the continuous L2 norm of a polynomial.
/// Rank-deficient B is accepted; the induced form can be a seminorm in c.
pub fn coordinate_norm_squared(
    basis: RationalMatrix<'_>,
    coordinates: &[Rational],
) -> Result<Rational, Error> {
    if basis.cols() != coordinates.len() {
        return Err(Error::DimensionMismatch);
    }
    if basis.rows() == 0 || basis.cols() == 0 {
        return Ok(Rational::ZERO);
    }
    let mut total = Rational::ZERO;
    for i in 0..basis.rows() {
        let mut row = Rational::ZERO;
        for (j, &c) in coordinates.iter().enumerate() {
            let value = basis.get(i, j).ok_or(Error::DimensionMismatch)?;
            row = row.checked_add(value.checked_mul(c)?)?;
        }
        total = total.checked_add(row.checked_mul(row)?)?;
    }
    Ok(total)
}
