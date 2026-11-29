//! Exact fixture correspondence and boundary controls for the v0.2 foundation.
use riemann_encabulator::{
    certificate::{verify_nonpositive_witness, verify_positive_factor, Verdict},
    energy,
    gram::{self, Gram2},
    interval::Interval,
    matrix::Matrix,
    numeric,
    rational::Rational,
    Error,
};
use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};

fn q(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn i64s(v: &[i128]) -> Vec<i64> {
    v.iter().map(|&x| i64::try_from(x).unwrap()).collect()
}

fn joined<T: ToString>(v: &[T]) -> String {
    v.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn interval(v: &[i64]) -> Interval {
    Interval::new(q(v[0], v[1]), q(v[2], v[3])).unwrap()
}

fn interval_text(x: Interval) -> String {
    format!("{},{}", x.lower(), x.upper())
}

fn check_case(op: &str, v: &[i128]) -> String {
    match op {
        "error" => [
            Error::DimensionMismatch,
            Error::InvalidDomain,
            Error::Overflow,
        ]
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("|"),
        "verdict" => format!(
            "{:?}|{:?}|{:?}",
            Verdict::Certified,
            Verdict::Refuted,
            Verdict::Inconclusive
        ),
        "add" => numeric::add(v[0], v[1]).unwrap().to_string(),
        "sub" => numeric::sub(v[0], v[1]).unwrap().to_string(),
        "mul" => numeric::mul(v[0], v[1]).unwrap().to_string(),
        "square" => numeric::square(v[0]).unwrap().to_string(),
        "dot" => {
            let n = usize::try_from(v[0]).unwrap();
            let w = i64s(&v[1..]);
            numeric::dot(&w[..n], &w[n..]).unwrap().to_string()
        }
        "matrix_view" | "matrix_sym" => {
            let n = usize::try_from(v[0]).unwrap();
            let m = usize::try_from(v[1]).unwrap();
            let data = i64s(&v[2..]);
            let a = Matrix::new(n, m, &data).unwrap();
            if op == "matrix_sym" {
                return a.is_symmetric().to_string();
            }
            assert_eq!(a.rows(), n);
            assert_eq!(a.cols(), m);
            assert_eq!(a.get(n, 0), None);
            assert_eq!(a.get(0, m), None);
            assert_eq!(a.row(n), None);
            if n == 0 || m == 0 {
                assert_eq!(a.get(0, 0), None);
                if n > 0 {
                    assert_eq!(a.row(n - 1), Some(&[][..]));
                }
                format!("{},{},None,None,None", a.rows(), a.cols())
            } else {
                format!(
                    "{},{},{},{},{}",
                    a.rows(),
                    a.cols(),
                    a.get(0, 0).unwrap(),
                    a.get(n - 1, m - 1).unwrap(),
                    joined(a.row(n - 1).unwrap())
                )
            }
        }
        "matrix_quad" => {
            let n = usize::try_from(v[0]).unwrap();
            let data = i64s(&v[1..]);
            let a = Matrix::new(n, n, &data[..n * n]).unwrap();
            a.quadratic(&data[n * n..]).unwrap().to_string()
        }
        "gram_type" | "gram_det" => {
            let g = Gram2 {
                aa: v[0],
                ab: v[1],
                bb: v[2],
            };
            assert_eq!(
                g,
                Gram2 {
                    aa: v[0],
                    ab: v[1],
                    bb: v[2]
                }
            );
            if op == "gram_det" {
                g.determinant().unwrap().to_string()
            } else {
                joined(&[g.aa, g.ab, g.bb])
            }
        }
        "gram_cross" | "gram_weighted" => {
            let n = usize::try_from(v[0]).unwrap();
            let data = i64s(&v[1..]);
            let (w, a, b) = (&data[..n], &data[n..2 * n], &data[2 * n..]);
            if op == "gram_cross" {
                gram::weighted_inner_product(w, a, b).unwrap().to_string()
            } else {
                let g = gram::weighted_gram(w, a, b).unwrap();
                joined(&[g.aa, g.ab, g.bb])
            }
        }
        "energy_square" | "energy_positive" => {
            let n = usize::try_from(v[0]).unwrap();
            let data = i64s(&v[1..]);
            let answer = if op == "energy_square" {
                energy::weighted_square_sum(&data[..n], &data[n..])
            } else {
                energy::weighted_positive_square_sum(&data[..n], &data[n..])
            };
            answer.unwrap().to_string()
        }
        "cert_factor" => {
            let n = usize::try_from(v[0]).unwrap();
            let m = usize::try_from(v[1]).unwrap();
            let tau = i64::try_from(v[2]).unwrap();
            let data = i64s(&v[3..]);
            let a = Matrix::new(n, n, &data[..n * n]).unwrap();
            let r = Matrix::new(n, m, &data[n * n..]).unwrap();
            format!("{:?}", verify_positive_factor(a, r, tau).unwrap())
        }
        "cert_witness" => {
            let n = usize::try_from(v[0]).unwrap();
            let data = i64s(&v[1..]);
            let a = Matrix::new(n, n, &data[..n * n]).unwrap();
            format!(
                "{:?}",
                verify_nonpositive_witness(a, &data[n * n..]).unwrap()
            )
        }
        "rational_repr" | "rational_order" | "rational_add" | "rational_sub" | "rational_mul"
        | "rational_div" | "rational_neg" => {
            let data = i64s(v);
            let a = q(data[0], data[1]);
            if op == "rational_repr" {
                assert_eq!(a, q(a.numerator(), a.denominator()));
                assert_eq!(Rational::from_integer(data[0]), q(data[0], 1));
                assert_eq!(Rational::ZERO, q(0, 1));
                assert_eq!(Rational::ONE, q(1, 1));
                return format!("{}/{}", a.numerator(), a.denominator());
            }
            if op == "rational_neg" {
                return a.checked_neg().unwrap().to_string();
            }
            let b = q(data[2], data[3]);
            match op {
                "rational_order" => {
                    let order = a.cmp(&b);
                    assert_eq!(a.partial_cmp(&b), Some(order));
                    assert_eq!(a == b, order.is_eq());
                    assert_eq!(a < b, order.is_lt());
                    assert_eq!(a > b, order.is_gt());
                    match order {
                        core::cmp::Ordering::Less => "less".to_owned(),
                        core::cmp::Ordering::Greater => "greater".to_owned(),
                        core::cmp::Ordering::Equal => "equal".to_owned(),
                    }
                }
                "rational_add" => a.checked_add(b).unwrap().to_string(),
                "rational_sub" => a.checked_sub(b).unwrap().to_string(),
                "rational_mul" => a.checked_mul(b).unwrap().to_string(),
                "rational_div" => a.checked_div(b).unwrap().to_string(),
                _ => panic!("unmapped rational fixture"),
            }
        }
        "interval_repr" | "interval_add" | "interval_sub" | "interval_mul" | "interval_div" => {
            let data = i64s(v);
            let a = interval(&data[..4]);
            assert!(a.contains(a.lower()));
            assert!(a.contains(a.upper()));
            assert_eq!(Interval::point(a.lower()).upper(), a.lower());
            if op == "interval_repr" {
                return interval_text(a);
            }
            let b = interval(&data[4..]);
            let c = match op {
                "interval_add" => a.checked_add(b),
                "interval_sub" => a.checked_sub(b),
                "interval_mul" => a.checked_mul(b),
                "interval_div" => a.checked_div(b),
                _ => panic!("unmapped interval fixture"),
            };
            interval_text(c.unwrap())
        }
        _ => panic!("unknown exact fixture operation {op}"),
    }
}

#[test]
fn shared_foundation_cases() {
    let mut ids = BTreeSet::new();
    for line in include_str!("fixtures/foundation.tsv").lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 4);
        let id = fields[0];
        assert!(ids.insert(id), "duplicate case {id}");
        let v: Vec<i128> = if fields[2].is_empty() {
            Vec::new()
        } else {
            fields[2].split(',').map(|x| x.parse().unwrap()).collect()
        };
        assert_eq!(check_case(fields[1], &v), fields[3], "case {id}");
        println!("RUST_REFERENCE_CASE {id}: PASS");
    }
    assert_eq!(ids.len(), 43);
}

#[test]
fn error_and_verdict_controls() {
    let errors = [
        Error::DimensionMismatch,
        Error::InvalidDomain,
        Error::Overflow,
    ];
    for (i, a) in errors.iter().enumerate() {
        let _: &dyn core::error::Error = a;
        for (j, b) in errors.iter().enumerate() {
            assert_eq!(a == b, i == j);
        }
    }
    assert_eq!(errors[0].to_string(), "dimension mismatch");
    assert_eq!(errors[1].to_string(), "invalid mathematical domain");
    assert_eq!(errors[2].to_string(), "arithmetic overflow");
    let verdicts = [Verdict::Certified, Verdict::Refuted, Verdict::Inconclusive];
    for (i, a) in verdicts.iter().enumerate() {
        for (j, b) in verdicts.iter().enumerate() {
            assert_eq!(a == b, i == j);
        }
    }
}

#[test]
fn numeric_boundary_controls() {
    assert_eq!(numeric::add(i128::MAX, 1), Err(Error::Overflow));
    assert_eq!(numeric::add(i128::MIN, -1), Err(Error::Overflow));
    assert_eq!(numeric::sub(i128::MIN, 1), Err(Error::Overflow));
    assert_eq!(numeric::sub(i128::MAX, -1), Err(Error::Overflow));
    assert_eq!(numeric::mul(i128::MIN, -1), Err(Error::Overflow));
    assert_eq!(numeric::square(i128::MIN), Err(Error::Overflow));
    assert_eq!(numeric::dot(&[1], &[]), Err(Error::DimensionMismatch));
    assert_eq!(
        numeric::dot(&[i64::MIN, i64::MIN], &[i64::MIN, i64::MIN]),
        Err(Error::Overflow)
    );
    // A representable final cancellation may still fail at an earlier sum.
    assert_eq!(
        numeric::dot(&[i64::MIN; 4], &[i64::MIN, i64::MIN, i64::MAX, i64::MAX]),
        Err(Error::Overflow)
    );
    assert_eq!(numeric::dot(&[i64::MAX, i64::MAX], &[1, -1]), Ok(0));
}

#[test]
fn matrix_boundary_controls() {
    let a = Matrix::new(usize::MAX, 0, &[]).unwrap();
    assert_eq!(a.rows(), usize::MAX);
    assert_eq!(a.row(usize::MAX - 1), Some(&[][..]));
    assert_eq!(a.get(usize::MAX - 1, 0), None);
    assert!(!a.is_symmetric());
    let b = Matrix::new(0, usize::MAX, &[]).unwrap();
    assert_eq!(b.cols(), usize::MAX);
    assert_eq!(b.row(0), None);
    assert!(!b.is_symmetric());
    assert!(Matrix::new(0, 0, &[]).unwrap().is_symmetric());
    assert_eq!(
        Matrix::new(usize::MAX, 2, &[]).unwrap_err(),
        Error::Overflow
    );
    assert_eq!(
        Matrix::new(2, 2, &[1]).unwrap_err(),
        Error::DimensionMismatch
    );
    let m = Matrix::new(2, 2, &[1, 2, 0, 1]).unwrap();
    assert!(!m.is_symmetric());
    assert_eq!(m.get(usize::MAX, 0), None);
    assert_eq!(m.quadratic(&[1]), Err(Error::DimensionMismatch));
    assert_eq!(a.quadratic(&[]), Err(Error::DimensionMismatch));
    let large = Matrix::new(1, 1, &[i64::MAX]).unwrap();
    assert_eq!(large.quadratic(&[i64::MAX]), Err(Error::Overflow));
}

#[test]
fn gram_energy_controls() {
    let g = Gram2 {
        aa: 1,
        ab: 0,
        bb: -1,
    };
    assert_eq!(g.determinant(), Ok(-1));
    assert_eq!(
        Gram2 {
            aa: i128::MAX,
            ab: i128::MAX,
            bb: i128::MAX
        }
        .determinant(),
        Err(Error::Overflow)
    );
    assert_eq!(gram::weighted_gram(&[1, -1], &[1, 0], &[0, 1]).unwrap(), g);
    assert_eq!(
        gram::weighted_gram(&[1], &[], &[1]),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        gram::weighted_inner_product(&[1], &[1], &[]),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        gram::weighted_inner_product(&[i64::MAX], &[i64::MAX], &[i64::MAX]),
        Err(Error::Overflow)
    );
    assert_eq!(energy::weighted_square_sum(&[-2], &[3]), Ok(-18));
    assert_eq!(
        energy::weighted_square_sum(&[1], &[]),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        energy::weighted_square_sum(&[i64::MAX], &[i64::MAX]),
        Err(Error::Overflow)
    );
    assert_eq!(
        energy::weighted_positive_square_sum(&[i64::MAX], &[i64::MIN]),
        Ok(0)
    );
    assert_eq!(energy::weighted_positive_square_sum(&[-2], &[3]), Ok(-18));
    assert_eq!(
        energy::weighted_positive_square_sum(&[1], &[]),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        energy::weighted_positive_square_sum(&[i64::MAX], &[i64::MAX]),
        Err(Error::Overflow)
    );
}

#[test]
fn certificate_boundary_controls() {
    let a = Matrix::new(1, 1, &[1]).unwrap();
    let empty = Matrix::new(1, 0, &[]).unwrap();
    let zero = Matrix::new(1, 1, &[0]).unwrap();
    assert_eq!(
        verify_positive_factor(zero, empty, 1),
        Ok(Verdict::Inconclusive)
    );
    assert_eq!(verify_positive_factor(a, empty, 2), Ok(Verdict::Certified));
    // Positive matrix, unsuccessful supplied factor.
    let oversized = Matrix::new(1, 1, &[10]).unwrap();
    assert_eq!(
        verify_positive_factor(a, oversized, 1),
        Ok(Verdict::Inconclusive)
    );
    assert_eq!(
        verify_positive_factor(a, empty, 0),
        Err(Error::InvalidDomain)
    );
    assert_eq!(
        verify_positive_factor(a, empty, -1),
        Err(Error::InvalidDomain)
    );
    assert_eq!(
        verify_positive_factor(a, Matrix::new(2, 0, &[]).unwrap(), 1),
        Err(Error::DimensionMismatch)
    );
    let huge = Matrix::new(1, 1, &[i64::MIN]).unwrap();
    assert_eq!(verify_positive_factor(zero, huge, 1), Err(Error::Overflow));
    assert_eq!(
        verify_nonpositive_witness(a, &[0]),
        Err(Error::InvalidDomain)
    );
    assert_eq!(
        verify_nonpositive_witness(a, &[]),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(verify_nonpositive_witness(zero, &[1]), Ok(Verdict::Refuted));
    let negative = Matrix::new(1, 1, &[-1]).unwrap();
    let positive = Matrix::new(1, 1, &[4]).unwrap();
    assert_eq!(
        verify_nonpositive_witness(negative, &[1]),
        Ok(Verdict::Refuted)
    );
    assert_eq!(
        verify_nonpositive_witness(positive, &[1]),
        Ok(Verdict::Inconclusive)
    );
    let nonsymmetric = Matrix::new(2, 2, &[1, 2, 0, 1]).unwrap();
    assert_eq!(
        verify_nonpositive_witness(nonsymmetric, &[1, 1]),
        Err(Error::InvalidDomain)
    );
}

fn hash(q: Rational) -> u64 {
    let mut h = DefaultHasher::new();
    q.hash(&mut h);
    h.finish()
}

#[test]
fn rational_boundary_controls() {
    let min = q(i64::MIN, 1);
    let max = q(i64::MAX, 1);
    let one = Rational::ONE;
    let zero = Rational::ZERO;
    assert_eq!(Rational::new(1, 0), Err(Error::InvalidDomain));
    assert_eq!(Rational::new(1, -1), Err(Error::InvalidDomain));
    assert_eq!(q(i64::MIN, 2), q(i64::MIN / 2, 1));
    assert_eq!(q(0, i64::MAX), zero);
    assert_eq!(q(2, 4), q(1, 2));
    assert_eq!(hash(q(2, 4)), hash(q(1, 2)));
    assert_eq!(q(2, 4).cmp(&q(1, 2)), core::cmp::Ordering::Equal);
    assert_eq!(max.checked_add(one), Err(Error::Overflow));
    assert_eq!(min.checked_sub(one), Err(Error::Overflow));
    assert_eq!(min.checked_sub(min), Ok(zero));
    assert_eq!(min.checked_neg(), Err(Error::Overflow));
    assert_eq!(min.checked_div(min), Ok(one));
    assert_eq!(min.checked_div(q(-1, 1)), Err(Error::Overflow));
    assert_eq!(one.checked_div(zero), Err(Error::InvalidDomain));
    assert_eq!(max.checked_mul(max), Err(Error::Overflow));
    let a = q(1, i64::MAX);
    assert_eq!(a.checked_mul(a), Err(Error::Overflow));
    assert_eq!(max.checked_mul(a), Ok(one));
}

#[test]
fn interval_boundary_controls() {
    let zero = Rational::ZERO;
    let one = Rational::ONE;
    let a = Interval::point(one);
    assert_eq!(Interval::new(one, zero), Err(Error::InvalidDomain));
    let b = Interval::new(q(-1, 1), one).unwrap();
    assert!(b.contains(b.lower()) && b.contains(b.upper()));
    assert!(!b.contains(q(2, 1)));
    for divisor in [
        Interval::point(zero),
        Interval::new(q(-1, 1), zero).unwrap(),
        Interval::new(zero, one).unwrap(),
        b,
    ] {
        assert_eq!(a.checked_div(divisor), Err(Error::InvalidDomain));
    }
    assert_eq!(
        a.checked_div(Interval::new(q(-4, 1), q(-2, 1)).unwrap()),
        Interval::new(q(-1, 2), q(-1, 4))
    );
    let min = Interval::point(q(i64::MIN, 1));
    let max = Interval::point(q(i64::MAX, 1));
    // Documented intermediate reciprocal limitation; not a wrong numeric result.
    assert_eq!(min.lower().checked_div(min.lower()), Ok(one));
    assert_eq!(min.checked_div(min), Err(Error::Overflow));
    assert_eq!(max.checked_add(a), Err(Error::Overflow));
    assert_eq!(min.checked_sub(a), Err(Error::Overflow));
    assert_eq!(max.checked_mul(max), Err(Error::Overflow));
}
