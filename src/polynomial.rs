//! Ordinary polynomials with ascending-degree exact rational coefficients.
//!
//! The empty slice and any all-zero slice represent the zero polynomial.
//! Trailing zero coefficients are ignored when determining degree and size.

use crate::{rational::Rational, Error};

fn effective_len(coefficients: &[Rational]) -> usize {
    coefficients
        .iter()
        .rposition(|&c| c != Rational::ZERO)
        .map_or(0, |i| i + 1)
}

/// Mathematical degree, or `None` for the zero polynomial.
pub fn degree(coefficients: &[Rational]) -> Option<usize> {
    effective_len(coefficients).checked_sub(1)
}

/// Evaluate the polynomial by checked Horner arithmetic.
pub fn evaluate(coefficients: &[Rational], x: Rational) -> Result<Rational, Error> {
    coefficients[..effective_len(coefficients)]
        .iter()
        .rev()
        .try_fold(Rational::ZERO, |acc, &c| acc.checked_mul(x)?.checked_add(c))
}

/// Evaluate the formal derivative of the given order without a temporary polynomial.
/// Order zero is ordinary evaluation; orders above the degree return zero.
/// Each falling-factorial multiplication must fit the rational representation.
pub fn evaluate_derivative(
    coefficients: &[Rational],
    order: usize,
    x: Rational,
) -> Result<Rational, Error> {
    let len = effective_len(coefficients);
    if order >= len {
        return Ok(Rational::ZERO);
    }
    let mut acc = Rational::ZERO;
    for (i, &value) in coefficients[..len].iter().enumerate().skip(order).rev() {
        let mut c = value;
        if c != Rational::ZERO {
            for j in 0..order {
                let factor = i64::try_from(i - j).map_err(|_| Error::Overflow)?;
                c = c.checked_mul(Rational::from_integer(factor))?;
            }
        }
        acc = acc.checked_mul(x)?.checked_add(c)?;
    }
    Ok(acc)
}

/// Write the formal first derivative. Output length must equal the effective
/// input length minus one, saturating at zero. Arithmetic failure invalidates
/// the entire output; a length mismatch leaves it unchanged.
pub fn derivative_into(coefficients: &[Rational], out: &mut [Rational]) -> Result<(), Error> {
    let len = effective_len(coefficients);
    if out.len() != len.saturating_sub(1) {
        return Err(Error::DimensionMismatch);
    }
    for (i, slot) in out.iter_mut().enumerate() {
        let c = coefficients[i + 1];
        *slot = if c == Rational::ZERO {
            Rational::ZERO
        } else {
            let factor = i64::try_from(i + 1).map_err(|_| Error::Overflow)?;
            c.checked_mul(Rational::from_integer(factor))?
        };
    }
    Ok(())
}

/// Add polynomials into a caller-owned slice of length equal to the maximum
/// effective input length. Trailing zero output coefficients are permitted.
/// A length mismatch does not write; an arithmetic failure invalidates output.
pub fn add_into(a: &[Rational], b: &[Rational], out: &mut [Rational]) -> Result<(), Error> {
    if out.len() != effective_len(a).max(effective_len(b)) {
        return Err(Error::DimensionMismatch);
    }
    for (i, slot) in out.iter_mut().enumerate() {
        let x = a.get(i).copied().unwrap_or(Rational::ZERO);
        let y = b.get(i).copied().unwrap_or(Rational::ZERO);
        *slot = x.checked_add(y)?;
    }
    Ok(())
}

/// Multiply polynomials into a caller-owned slice. If either polynomial is
/// zero, the output is empty; otherwise its length is the sum of the effective
/// degrees plus one. Shape/size failures do not write; an arithmetic failure
/// invalidates the entire output. No allocation or scratch buffer is required.
pub fn multiply_into(a: &[Rational], b: &[Rational], out: &mut [Rational]) -> Result<(), Error> {
    let (m, n) = (effective_len(a), effective_len(b));
    let len = if m == 0 || n == 0 {
        0
    } else {
        (m - 1).checked_add(n).ok_or(Error::Overflow)?
    };
    if out.len() != len {
        return Err(Error::DimensionMismatch);
    }
    out.fill(Rational::ZERO);
    if len == 0 {
        return Ok(());
    }
    for (i, &x) in a[..m].iter().enumerate() {
        for (j, &y) in b[..n].iter().enumerate() {
            out[i + j] = out[i + j].checked_add(x.checked_mul(y)?)?;
        }
    }
    Ok(())
}

/// Interpolate at distinct rational nodes, returning ascending-degree coefficients.
/// All four slices must have the same length. Empty data give the zero polynomial;
/// otherwise the output is the unique polynomial of degree less than the length.
/// Duplicate nodes are invalid, even if their values agree. Validation failures
/// leave both buffers unchanged; arithmetic failure invalidates both buffers.
/// Uses caller-owned divided-difference scratch, not heap storage or a tolerance.
pub fn interpolate_into(
    nodes: &[Rational],
    values: &[Rational],
    out: &mut [Rational],
    scratch: &mut [Rational],
) -> Result<(), Error> {
    let n = nodes.len();
    if values.len() != n || out.len() != n || scratch.len() != n {
        return Err(Error::DimensionMismatch);
    }
    for (i, &node) in nodes.iter().enumerate() {
        if nodes[..i].contains(&node) {
            return Err(Error::InvalidDomain);
        }
    }
    if n == 0 {
        return Ok(());
    }
    scratch.copy_from_slice(values);
    for order in 1..n {
        for i in (order..n).rev() {
            let numerator = scratch[i].checked_sub(scratch[i - 1])?;
            let denominator = nodes[i].checked_sub(nodes[i - order])?;
            scratch[i] = numerator.checked_div(denominator)?;
        }
    }
    out.fill(Rational::ZERO);
    out[0] = scratch[n - 1];
    for j in (0..n - 1).rev() {
        let d = n - 1 - j;
        out[d] = out[d - 1];
        for k in (1..d).rev() {
            out[k] = out[k - 1].checked_sub(nodes[j].checked_mul(out[k])?)?;
        }
        out[0] = scratch[j].checked_sub(nodes[j].checked_mul(out[0])?)?;
    }
    Ok(())
}
