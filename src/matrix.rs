//! Borrowed row-major integer matrices.

use crate::{numeric, rational::Rational, Error};

/// Validated rectangular matrix view. Empty dimensions are representable.
#[derive(Clone, Copy, Debug)]
pub struct Matrix<'a> {
    rows: usize,
    cols: usize,
    entries: &'a [i64],
}

impl<'a> Matrix<'a> {
    /// Construct a view; shape arithmetic is checked before indexing.
    pub fn new(rows: usize, cols: usize, entries: &'a [i64]) -> Result<Self, Error> {
        let count = rows.checked_mul(cols).ok_or(Error::Overflow)?;
        if count != entries.len() {
            return Err(Error::DimensionMismatch);
        }
        Ok(Self {
            rows,
            cols,
            entries,
        })
    }

    pub const fn rows(self) -> usize {
        self.rows
    }

    pub const fn cols(self) -> usize {
        self.cols
    }

    /// Access a single entry, returning `None` outside the matrix.
    pub fn get(self, row: usize, col: usize) -> Option<i64> {
        if row >= self.rows || col >= self.cols {
            return None;
        }
        self.entries.get(row * self.cols + col).copied()
    }

    /// Access one row without allocating.
    pub fn row(self, row: usize) -> Option<&'a [i64]> {
        if row >= self.rows {
            return None;
        }
        let start = row * self.cols;
        self.entries.get(start..start + self.cols)
    }

    /// Check exact transpose symmetry. Non-square matrices return false.
    pub fn is_symmetric(self) -> bool {
        if self.rows != self.cols {
            return false;
        }
        for i in 0..self.rows {
            for j in 0..i {
                if self.get(i, j) != self.get(j, i) {
                    return false;
                }
            }
        }
        true
    }

    /// Exact x^T A x when all intermediates fit. A need not be symmetric.
    pub fn quadratic(self, x: &[i64]) -> Result<i128, Error> {
        if self.rows != self.cols || self.cols != x.len() {
            return Err(Error::DimensionMismatch);
        }
        let mut sum = 0;
        for (i, &xi) in x.iter().enumerate() {
            let row = self.row(i).ok_or(Error::DimensionMismatch)?;
            let term = numeric::mul(i128::from(xi), numeric::dot(row, x)?)?;
            sum = numeric::add(sum, term)?;
        }
        Ok(sum)
    }
}

/// Validated borrowed rational matrix with a constant-time logical transpose.
/// Construction uses row-major storage; the transposed view borrows that same slice.
#[derive(Clone, Copy, Debug)]
pub struct RationalMatrix<'a> {
    base_rows: usize,
    base_cols: usize,
    entries: &'a [Rational],
    transposed: bool,
}

impl<'a> RationalMatrix<'a> {
    /// Construct a row-major view. Empty dimensions are valid.
    pub fn new(rows: usize, cols: usize, entries: &'a [Rational]) -> Result<Self, Error> {
        let count = rows.checked_mul(cols).ok_or(Error::Overflow)?;
        if count != entries.len() {
            return Err(Error::DimensionMismatch);
        }
        Ok(Self {
            base_rows: rows,
            base_cols: cols,
            entries,
            transposed: false,
        })
    }

    /// Logical row count.
    pub const fn rows(self) -> usize {
        if self.transposed {
            self.base_cols
        } else {
            self.base_rows
        }
    }

    /// Logical column count.
    pub const fn cols(self) -> usize {
        if self.transposed {
            self.base_rows
        } else {
            self.base_cols
        }
    }

    /// Access a logical entry, returning `None` outside the matrix.
    pub fn get(self, row: usize, col: usize) -> Option<Rational> {
        if row >= self.rows() || col >= self.cols() {
            return None;
        }
        let index = if self.transposed {
            col * self.base_cols + row
        } else {
            row * self.base_cols + col
        };
        self.entries.get(index).copied()
    }

    /// Swap logical dimensions and indices, without copying or allocating entries.
    pub const fn transpose(mut self) -> Self {
        self.transposed = !self.transposed;
        self
    }

    /// Check exact transpose symmetry. The empty square is symmetric.
    pub fn is_symmetric(self) -> bool {
        if self.rows() != self.cols() {
            return false;
        }
        for i in 0..self.rows() {
            for j in 0..i {
                if self.get(i, j) != self.get(j, i) {
                    return false;
                }
            }
        }
        true
    }

    /// Exact x^T A x on success. The matrix need not be symmetric.
    /// The operation uses checked rational row sums and an outer sum.
    pub fn quadratic(self, x: &[Rational]) -> Result<Rational, Error> {
        if self.rows() != self.cols() || self.cols() != x.len() {
            return Err(Error::DimensionMismatch);
        }
        let mut sum = Rational::ZERO;
        for (i, &xi) in x.iter().enumerate() {
            let mut row_sum = Rational::ZERO;
            for (j, &xj) in x.iter().enumerate() {
                let a = self.get(i, j).ok_or(Error::DimensionMismatch)?;
                row_sum = row_sum.checked_add(a.checked_mul(xj)?)?;
            }
            sum = sum.checked_add(xi.checked_mul(row_sum)?)?;
        }
        Ok(sum)
    }

    /// Write the exact product to a caller-owned row-major output slice.
    ///
    /// Dimensions and exact output length are checked before any write. Empty
    /// output shapes return immediately; a zero inner dimension fills with zero.
    /// Shape/size failures leave `out` unchanged. An arithmetic failure may leave
    /// a partially written output, which the caller must discard in its entirety.
    /// No allocation or additional workspace is required.
    pub fn mul_into(self, rhs: RationalMatrix<'_>, out: &mut [Rational]) -> Result<(), Error> {
        let (m, k, n) = (self.rows(), self.cols(), rhs.cols());
        if k != rhs.rows() {
            return Err(Error::DimensionMismatch);
        }
        let count = m.checked_mul(n).ok_or(Error::Overflow)?;
        if count != out.len() {
            return Err(Error::DimensionMismatch);
        }
        if count == 0 {
            return Ok(());
        }
        if k == 0 {
            out.fill(Rational::ZERO);
            return Ok(());
        }
        for i in 0..m {
            for j in 0..n {
                let mut sum = Rational::ZERO;
                for h in 0..k {
                    let a = self.get(i, h).ok_or(Error::DimensionMismatch)?;
                    let b = rhs.get(h, j).ok_or(Error::DimensionMismatch)?;
                    sum = sum.checked_add(a.checked_mul(b)?)?;
                }
                out[i * n + j] = sum;
            }
        }
        Ok(())
    }
}
