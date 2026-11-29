//! Borrowed row-major integer matrices.

use crate::{numeric, Error};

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
