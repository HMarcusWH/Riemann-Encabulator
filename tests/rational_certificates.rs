//! Shared exact-data certificate cases and bounded representation controls.
use riemann_encabulator::{
    certificate::{verify_rational_nonpositive_witness, verify_rational_positive_factor, Verdict},
    matrix::RationalMatrix,
    rational::Rational,
    Error,
};
use std::collections::BTreeSet;

fn q(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn parse_q(raw: &str) -> Rational {
    if let Some((n, d)) = raw.split_once('/') {
        q(n.parse().unwrap(), d.parse().unwrap())
    } else {
        Rational::from_integer(raw.parse().unwrap())
    }
}

fn vec(raw: &str) -> Vec<Rational> {
    if raw == "-" {
        Vec::new()
    } else {
        raw.split(',').map(parse_q).collect()
    }
}

struct MatrixData {
    rows: usize,
    cols: usize,
    transposed: bool,
    entries: Vec<Rational>,
}

impl MatrixData {
    fn parse(raw: &str) -> Self {
        let (shape, values) = raw.split_once(':').unwrap();
        let dims: Vec<usize> = shape.split(',').map(|s| s.parse().unwrap()).collect();
        assert_eq!(dims.len(), 3);
        assert!(dims[2] <= 1);
        Self {
            rows: dims[0],
            cols: dims[1],
            transposed: dims[2] == 1,
            entries: vec(values),
        }
    }

    fn view(&self) -> RationalMatrix<'_> {
        let view = RationalMatrix::new(self.rows, self.cols, &self.entries).unwrap();
        if self.transposed {
            view.transpose()
        } else {
            view
        }
    }
}

fn verdict_text(value: Result<Verdict, Error>) -> String {
    match value {
        Ok(v) => format!("{v:?}"),
        Err(e) => format!("Err({e:?})"),
    }
}

#[test]
fn shared_rational_certificate_cases() {
    let mut ids = BTreeSet::new();
    for line in include_str!("fixtures/rational_certificates.tsv").lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 4);
        let id = fields[0];
        assert!(ids.insert(id), "duplicate case {id}");
        let args: Vec<_> = fields[2].split(';').collect();
        let a = MatrixData::parse(args[0]);
        let result = match fields[1] {
            "factor" => {
                assert_eq!(args.len(), 3);
                let r = MatrixData::parse(args[1]);
                verify_rational_positive_factor(a.view(), r.view(), parse_q(args[2]))
            }
            "witness" => {
                assert_eq!(args.len(), 2);
                verify_rational_nonpositive_witness(a.view(), &vec(args[1]))
            }
            _ => panic!("unknown rational certificate fixture operation"),
        };
        assert_eq!(verdict_text(result), fields[3], "case {id}");
        println!("RUST_REFERENCE_CASE {id}: PASS");
    }
    assert_eq!(ids.len(), 38);
}

#[test]
fn rational_factor_boundary_controls() {
    let one = Rational::ONE;
    let zero = Rational::ZERO;
    let half = q(1, 2);
    let a_data = [one];
    let a = RationalMatrix::new(1, 1, &a_data).unwrap();
    let negative_data = [q(-1, 1)];
    let negative = RationalMatrix::new(1, 1, &negative_data).unwrap();
    let r = RationalMatrix::new(1, 0, &[]).unwrap();
    assert_eq!(
        verify_rational_positive_factor(a, r, half),
        Ok(Verdict::Inconclusive)
    );
    assert_eq!(
        verify_rational_positive_factor(negative, r, q(-1, 1)),
        Err(Error::InvalidDomain)
    );
    assert_eq!(
        verify_rational_positive_factor(a, r, zero),
        Err(Error::InvalidDomain)
    );
    // Positive matrix with an unsuitable proposed factor is not refuted.
    let large_data = [q(10, 1)];
    let large = RationalMatrix::new(1, 1, &large_data).unwrap();
    assert_eq!(
        verify_rational_positive_factor(a, large, one),
        Ok(Verdict::Inconclusive)
    );
    let empty = RationalMatrix::new(0, 0, &[]).unwrap();
    assert_eq!(
        verify_rational_positive_factor(empty, empty, one),
        Err(Error::InvalidDomain)
    );
    let rectangle = RationalMatrix::new(usize::MAX, 0, &[]).unwrap();
    assert_eq!(
        verify_rational_positive_factor(rectangle, r, one),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        verify_rational_positive_factor(a, rectangle, one),
        Err(Error::DimensionMismatch)
    );
    let nonsymmetric_data = [one, one, zero, one];
    let nonsymmetric = RationalMatrix::new(2, 2, &nonsymmetric_data).unwrap();
    let r2 = RationalMatrix::new(2, 0, &[]).unwrap();
    assert_eq!(
        verify_rational_positive_factor(nonsymmetric, r2, one),
        Err(Error::InvalidDomain)
    );
}

#[test]
fn rational_factor_overflow_controls() {
    let one = Rational::ONE;
    let max = q(i64::MAX, 1);
    let min = q(i64::MIN, 1);
    let max_data = [max];
    let min_data = [min];
    let a_max = RationalMatrix::new(1, 1, &max_data).unwrap();
    let a_min = RationalMatrix::new(1, 1, &min_data).unwrap();
    let empty = RationalMatrix::new(1, 0, &[]).unwrap();
    let a_data = [one];
    let a = RationalMatrix::new(1, 1, &a_data).unwrap();
    // Gram multiplication and Gram accumulation can independently overflow.
    assert_eq!(
        verify_rational_positive_factor(a, a_max, one),
        Err(Error::Overflow)
    );
    let huge = q(3_000_000_000, 1);
    let gram_data = [huge, huge];
    let gram = RationalMatrix::new(1, 2, &gram_data).unwrap();
    assert_eq!(
        verify_rational_positive_factor(a, gram, one),
        Err(Error::Overflow)
    );
    assert_eq!(
        verify_rational_positive_factor(a_min, empty, one),
        Err(Error::Overflow)
    );
    let near_min_data = [q(i64::MIN + 1, 1)];
    let near_min = RationalMatrix::new(1, 1, &near_min_data).unwrap();
    // First residual subtraction fits, second subtraction overflows.
    assert_eq!(
        verify_rational_positive_factor(near_min, a, one),
        Err(Error::Overflow)
    );
    assert_eq!(
        verify_rational_positive_factor(a_max, empty, one),
        Err(Error::Overflow)
    );
    let d = q(3_000_000_001, 1);
    let residual_data = [d, Rational::ZERO, Rational::ZERO, d];
    let residual = RationalMatrix::new(2, 2, &residual_data).unwrap();
    let empty2 = RationalMatrix::new(2, 0, &[]).unwrap();
    // Individual residual squares fit, but the full Frobenius square does not.
    assert_eq!(
        verify_rational_positive_factor(residual, empty2, one),
        Err(Error::Overflow)
    );
    // Mathematically zero residual is insufficient if tau^2 cannot be stored.
    assert_eq!(
        verify_rational_positive_factor(a_max, empty, max),
        Err(Error::Overflow)
    );
    let tiny = q(1, i64::MAX);
    let tiny_data = [tiny];
    let a_tiny = RationalMatrix::new(1, 1, &tiny_data).unwrap();
    assert_eq!(
        verify_rational_positive_factor(a_tiny, empty, tiny),
        Err(Error::Overflow)
    );
}

#[test]
fn rational_witness_boundary_controls() {
    let one = Rational::ONE;
    let zero = Rational::ZERO;
    let half = q(1, 2);
    let rank_one_data = [half; 4];
    let rank_one = RationalMatrix::new(2, 2, &rank_one_data).unwrap();
    // Nonzero kernel vector refutes strict positivity, not semidefiniteness.
    assert_eq!(
        verify_rational_nonpositive_witness(rank_one, &[one, q(-1, 1)]),
        Ok(Verdict::Refuted)
    );
    assert_eq!(
        verify_rational_nonpositive_witness(rank_one, &[zero, zero]),
        Err(Error::InvalidDomain)
    );
    assert_eq!(
        verify_rational_nonpositive_witness(rank_one, &[one]),
        Err(Error::DimensionMismatch)
    );
    let indefinite_data = [q(10, 1), zero, zero, q(-1, 2)];
    let indefinite = RationalMatrix::new(2, 2, &indefinite_data).unwrap();
    assert_eq!(
        verify_rational_nonpositive_witness(indefinite, &[zero, one]),
        Ok(Verdict::Refuted)
    );
    assert_eq!(
        verify_rational_nonpositive_witness(indefinite, &[one, one]),
        Ok(Verdict::Inconclusive)
    );
    let rectangle = RationalMatrix::new(0, usize::MAX, &[]).unwrap();
    assert_eq!(
        verify_rational_nonpositive_witness(rectangle, &[]),
        Err(Error::DimensionMismatch)
    );
    let empty = RationalMatrix::new(0, 0, &[]).unwrap();
    assert_eq!(
        verify_rational_nonpositive_witness(empty, &[]),
        Err(Error::InvalidDomain)
    );
    let nonsymmetric_data = [one, one, zero, one];
    let nonsymmetric = RationalMatrix::new(2, 2, &nonsymmetric_data).unwrap();
    assert_eq!(
        verify_rational_nonpositive_witness(nonsymmetric, &[one, one]),
        Err(Error::InvalidDomain)
    );
}

#[test]
fn rational_witness_overflow_controls() {
    let max = q(i64::MAX, 1);
    let min = q(i64::MIN, 1);
    let max_data = [max];
    let min_data = [min];
    let a = RationalMatrix::new(1, 1, &max_data).unwrap();
    let b = RationalMatrix::new(1, 1, &min_data).unwrap();
    assert_eq!(
        verify_rational_nonpositive_witness(a, &[q(2, 1)]),
        Err(Error::Overflow)
    );
    assert_eq!(
        verify_rational_nonpositive_witness(b, &[Rational::ONE]),
        Ok(Verdict::Refuted)
    );
    let neg = max.checked_neg().unwrap();
    let cancel_data = [max, neg, neg, max];
    let cancel = RationalMatrix::new(2, 2, &cancel_data).unwrap();
    // The abstract quadratic value is zero, but this traversal cannot compute it.
    assert_eq!(
        verify_rational_nonpositive_witness(cancel, &[q(2, 1), q(2, 1)]),
        Err(Error::Overflow)
    );
}
