//! Ordinary exact block assembly and extraction over borrowed rational views.
use crate::{matrix::RationalMatrix, rational::Rational, Error};

/// Assemble the four logical rectangular blocks into caller-owned row-major storage.
/// Validate block compatibility, checked dimensions and output length before writing.
/// Empty outputs return immediately. No arithmetic on entries or workspace is needed.
pub fn assemble(
    a: RationalMatrix<'_>,
    b: RationalMatrix<'_>,
    c: RationalMatrix<'_>,
    d: RationalMatrix<'_>,
    out: &mut [Rational],
) -> Result<(), Error> {
    if a.rows() != b.rows()
        || c.rows() != d.rows()
        || a.cols() != c.cols()
        || b.cols() != d.cols()
    {
        return Err(Error::DimensionMismatch);
    }
    let rows = a.rows().checked_add(c.rows()).ok_or(Error::Overflow)?;
    let cols = a.cols().checked_add(b.cols()).ok_or(Error::Overflow)?;
    let size = rows.checked_mul(cols).ok_or(Error::Overflow)?;
    if out.len() != size {
        return Err(Error::DimensionMismatch);
    }
    if size == 0 {
        return Ok(());
    }
    for (index, cell) in out.iter_mut().enumerate() {
        let (i, j) = (index / cols, index % cols);
        let value = match (i < a.rows(), j < a.cols()) {
            (true, true) => a.get(i, j),
            (true, false) => b.get(i, j - a.cols()),
            (false, true) => c.get(i - a.rows(), j),
            (false, false) => d.get(i - a.rows(), j - a.cols()),
        };
        *cell = value.ok_or(Error::DimensionMismatch)?;
    }
    Ok(())
}

/// Copy a logical rectangular submatrix into caller-owned row-major storage.
/// Check endpoint addition, containment, output size and exact length before writing.
/// Zero-size extracts are allowed, including an empty interval at a matrix boundary.
pub fn extract_into(
    matrix: RationalMatrix<'_>,
    row_start: usize,
    col_start: usize,
    rows: usize,
    cols: usize,
    out: &mut [Rational],
) -> Result<(), Error> {
    let row_end = row_start.checked_add(rows).ok_or(Error::Overflow)?;
    let col_end = col_start.checked_add(cols).ok_or(Error::Overflow)?;
    if row_end > matrix.rows() || col_end > matrix.cols() {
        return Err(Error::DimensionMismatch);
    }
    let size = rows.checked_mul(cols).ok_or(Error::Overflow)?;
    if size != out.len() {
        return Err(Error::DimensionMismatch);
    }
    if size == 0 {
        return Ok(());
    }
    for (index, cell) in out.iter_mut().enumerate() {
        *cell = matrix
            .get(row_start + index / cols, col_start + index % cols)
            .ok_or(Error::DimensionMismatch)?;
    }
    Ok(())
}
