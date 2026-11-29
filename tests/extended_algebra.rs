//! Independent shared exact values and representation/domain controls for v0.3.
use riemann_encabulator::{
    energy::{
        rational_signed_energy, rational_weighted_positive_square_sum, rational_weighted_square_sum,
    },
    gram::{
        rational_nonnegative_gram_determinant, rational_ordered_minors, rational_weighted_gram,
        rational_weighted_inner_product, RationalGram2,
    },
    matrix::RationalMatrix,
    numeric::rational_dot,
    rational::Rational,
    Error,
};
use std::collections::BTreeSet;

fn q(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

fn parse_q(s: &str) -> Rational {
    match s.split_once('/') {
        Some((n, d)) => q(n.parse().unwrap(), d.parse().unwrap()),
        None => Rational::from_integer(s.parse().unwrap()),
    }
}

fn vec(s: &str) -> Vec<Rational> {
    if s == "-" {
        Vec::new()
    } else {
        s.split(',').map(parse_q).collect()
    }
}

fn text(v: &[Rational]) -> String {
    if v.is_empty() {
        "-".to_owned()
    } else {
        v.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    }
}

fn matrix_parts(s: &str) -> (usize, usize, bool, Vec<Rational>) {
    let (shape, data) = s.split_once(':').unwrap();
    let shape: Vec<_> = shape
        .split(',')
        .map(|v| v.parse::<usize>().unwrap())
        .collect();
    assert_eq!(shape.len(), 3);
    assert!(shape[2] <= 1);
    (shape[0], shape[1], shape[2] == 1, vec(data))
}

fn view(r: usize, c: usize, transpose: bool, data: &[Rational]) -> RationalMatrix<'_> {
    let a = RationalMatrix::new(r, c, data).unwrap();
    if transpose {
        a.transpose()
    } else {
        a
    }
}

fn matrix_text(a: RationalMatrix<'_>) -> String {
    let mut entries = Vec::new();
    for i in 0..a.rows() {
        for j in 0..a.cols() {
            let x = a.get(i, j).unwrap();
            assert_eq!(a.transpose().get(j, i), Some(x));
            assert_eq!(a.transpose().transpose().get(i, j), Some(x));
            entries.push(x);
        }
    }
    assert_eq!(a.get(a.rows(), 0), None);
    assert_eq!(a.get(0, a.cols()), None);
    assert_eq!(a.transpose().rows(), a.cols());
    assert_eq!(a.transpose().cols(), a.rows());
    assert_eq!(a.transpose().transpose().rows(), a.rows());
    assert_eq!(a.transpose().transpose().cols(), a.cols());
    format!("{},{}:{}", a.rows(), a.cols(), text(&entries))
}

fn evaluate(op: &str, args: &[&str]) -> String {
    match op {
        "dot" => rational_dot(&vec(args[0]), &vec(args[1]))
            .unwrap()
            .to_string(),
        "view" | "symmetry" | "quadratic" | "multiply" => {
            let (r, c, t, data) = matrix_parts(args[0]);
            let a = view(r, c, t, &data);
            match op {
                "view" => matrix_text(a),
                "symmetry" => a.is_symmetric().to_string(),
                "quadratic" => a.quadratic(&vec(args[1])).unwrap().to_string(),
                "multiply" => {
                    let (r, c, t, data_b) = matrix_parts(args[1]);
                    let b = view(r, c, t, &data_b);
                    let mut out = vec![q(7, 11); a.rows() * b.cols()];
                    a.mul_into(b, &mut out).unwrap();
                    text(&out)
                }
                _ => unreachable!(),
            }
        }
        "gram_type" | "determinant" => {
            let data = vec(args[0]);
            let g = RationalGram2 {
                aa: data[0],
                ab: data[1],
                bb: data[2],
            };
            assert_eq!(
                g,
                RationalGram2 {
                    aa: g.aa,
                    ab: g.ab,
                    bb: g.bb
                }
            );
            if op == "determinant" {
                g.determinant().unwrap().to_string()
            } else {
                text(&[g.aa, g.ab, g.bb])
            }
        }
        "cross" | "gram" | "ordered_minors" | "nonnegative_det" | "signed_energy" => {
            let (w, a, b) = (vec(args[0]), vec(args[1]), vec(args[2]));
            match op {
                "cross" => rational_weighted_inner_product(&w, &a, &b)
                    .unwrap()
                    .to_string(),
                "gram" => {
                    let g = rational_weighted_gram(&w, &a, &b).unwrap();
                    text(&[g.aa, g.ab, g.bb])
                }
                "ordered_minors" => rational_ordered_minors(&w, &a, &b).unwrap().to_string(),
                "nonnegative_det" => rational_nonnegative_gram_determinant(&w, &a, &b)
                    .unwrap()
                    .to_string(),
                "signed_energy" => rational_signed_energy(&w, &a, &b, parse_q(args[3]))
                    .unwrap()
                    .to_string(),
                _ => unreachable!(),
            }
        }
        "square_sum" => rational_weighted_square_sum(&vec(args[0]), &vec(args[1]))
            .unwrap()
            .to_string(),
        "positive_square_sum" => {
            rational_weighted_positive_square_sum(&vec(args[0]), &vec(args[1]))
                .unwrap()
                .to_string()
        }
        _ => panic!("unknown algebra fixture operation {op}"),
    }
}

#[test]
fn shared_extended_algebra_cases() {
    let mut ids = BTreeSet::new();
    for line in include_str!("fixtures/extended_algebra.tsv").lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 4);
        assert!(ids.insert(fields[0]), "duplicate case {}", fields[0]);
        let args: Vec<_> = fields[2].split(';').collect();
        assert_eq!(evaluate(fields[1], &args), fields[3], "case {}", fields[0]);
        println!("RUST_REFERENCE_CASE {}: PASS", fields[0]);
    }
    assert_eq!(ids.len(), 53);
}

#[test]
fn rational_dot_controls() {
    let (one, zero, max) = (Rational::ONE, Rational::ZERO, q(i64::MAX, 1));
    assert_eq!(rational_dot(&[], &[]), Ok(zero));
    assert_eq!(rational_dot(&[one], &[]), Err(Error::DimensionMismatch));
    assert_eq!(rational_dot(&[max], &[q(2, 1)]), Err(Error::Overflow));
    // Exact final value would be max; the intervening addition is unrepresentable.
    assert_eq!(
        rational_dot(&[max, one, q(-1, 1)], &[one; 3]),
        Err(Error::Overflow)
    );
    assert_eq!(rational_dot(&[max, max], &[one, q(-1, 1)]), Ok(zero));
}

#[test]
fn rational_view_controls() {
    let a = RationalMatrix::new(usize::MAX, 0, &[]).unwrap();
    let t = a.transpose();
    assert_eq!((t.rows(), t.cols()), (0, usize::MAX));
    assert_eq!(t.get(0, usize::MAX - 1), None);
    assert_eq!(a.get(usize::MAX - 1, 0), None);
    assert_eq!(t.transpose().rows(), usize::MAX);
    assert_eq!(
        RationalMatrix::new(usize::MAX, 2, &[]).unwrap_err(),
        Error::Overflow
    );
    assert_eq!(
        RationalMatrix::new(2, 2, &[Rational::ONE]).unwrap_err(),
        Error::DimensionMismatch
    );
    assert!(!a.is_symmetric());
    assert!(!t.is_symmetric());
    assert!(RationalMatrix::new(0, 0, &[]).unwrap().is_symmetric());
    let data = [q(1, 2), q(-2, 3), q(3, 4), q(4, 5)];
    let a = RationalMatrix::new(2, 2, &data).unwrap();
    assert!(!a.is_symmetric());
    assert!(!a.transpose().is_symmetric());
    assert_eq!(a.transpose().get(1, 0), Some(q(-2, 3)));
    assert_eq!(a.transpose().get(0, 1), Some(q(3, 4)));
    assert_eq!(a.get(usize::MAX, 1), None);
}

#[test]
fn rational_quadratic_controls() {
    let (one, zero, max) = (Rational::ONE, Rational::ZERO, q(i64::MAX, 1));
    let rect = RationalMatrix::new(usize::MAX, 0, &[]).unwrap();
    assert_eq!(rect.quadratic(&[]), Err(Error::DimensionMismatch));
    let data = [max];
    let square = RationalMatrix::new(1, 1, &data).unwrap();
    assert_eq!(square.quadratic(&[]), Err(Error::DimensionMismatch));
    assert_eq!(square.quadratic(&[q(2, 1)]), Err(Error::Overflow));
    assert_eq!(square.quadratic(&[one]), Ok(max));
    assert_eq!(
        RationalMatrix::new(0, 0, &[]).unwrap().quadratic(&[]),
        Ok(zero)
    );
}

#[test]
fn rational_product_controls() {
    let (one, zero, max) = (Rational::ONE, Rational::ZERO, q(i64::MAX, 1));
    let sentinel = q(7, 11);
    let huge_a = RationalMatrix::new(usize::MAX, 0, &[]).unwrap();
    let huge_b = RationalMatrix::new(0, usize::MAX, &[]).unwrap();
    let mut out = [sentinel];
    assert_eq!(huge_a.mul_into(huge_b, &mut out), Err(Error::Overflow));
    assert_eq!(out, [sentinel]);
    assert_eq!(
        huge_a.mul_into(RationalMatrix::new(0, 0, &[]).unwrap(), &mut []),
        Ok(())
    );
    assert_eq!(
        RationalMatrix::new(0, 0, &[])
            .unwrap()
            .mul_into(huge_b, &mut []),
        Ok(())
    );
    let data = [one];
    let a = RationalMatrix::new(1, 1, &data).unwrap();
    let empty = RationalMatrix::new(0, 1, &[]).unwrap();
    assert_eq!(a.mul_into(empty, &mut out), Err(Error::DimensionMismatch));
    assert_eq!(out, [sentinel]);
    assert_eq!(a.mul_into(a, &mut []), Err(Error::DimensionMismatch));
    let mut long = [sentinel; 2];
    assert_eq!(a.mul_into(a, &mut long), Err(Error::DimensionMismatch));
    assert_eq!(long, [sentinel; 2]);
    // The first cell succeeds; the second overflows. The entire output is invalid.
    let data_a = [one, max];
    let data_b = [q(2, 1)];
    let a = RationalMatrix::new(2, 1, &data_a).unwrap();
    let b = RationalMatrix::new(1, 1, &data_b).unwrap();
    assert_eq!(a.mul_into(b, &mut long), Err(Error::Overflow));
    let a = RationalMatrix::new(2, 0, &[]).unwrap();
    let b = RationalMatrix::new(0, 1, &[]).unwrap();
    assert_eq!(a.mul_into(b, &mut long), Ok(()));
    assert_eq!(long, [zero; 2]);
}

#[test]
fn rational_gram_controls() {
    let (one, zero, max) = (Rational::ONE, Rational::ZERO, q(i64::MAX, 1));
    let w = [one, q(-1, 1)];
    let a = [one, zero];
    let b = [zero, one];
    let g = rational_weighted_gram(&w, &a, &b).unwrap();
    assert_eq!(
        g,
        RationalGram2 {
            aa: one,
            ab: zero,
            bb: q(-1, 1)
        }
    );
    assert_eq!(g.determinant(), Ok(q(-1, 1)));
    assert_eq!(rational_ordered_minors(&w, &a, &b), Ok(q(-2, 1)));
    assert_eq!(
        rational_nonnegative_gram_determinant(&w, &a, &b),
        Err(Error::InvalidDomain)
    );
    // A negative weight is invalid even when it would give a zero determinant.
    assert_eq!(
        rational_nonnegative_gram_determinant(&[q(-1, 1)], &[zero], &[zero]),
        Err(Error::InvalidDomain)
    );
    // Shape validation must precede arithmetic or the weight-domain check.
    assert_eq!(
        rational_weighted_inner_product(&w, &a, &[]),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        rational_weighted_gram(&w, &[], &b),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        rational_ordered_minors(&w, &a, &[]),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        rational_nonnegative_gram_determinant(&w, &a, &[]),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        rational_weighted_inner_product(&[one], &[max], &[max]),
        Err(Error::Overflow)
    );
    assert_eq!(
        rational_weighted_gram(&[one], &[max], &[one]),
        Err(Error::Overflow)
    );
    assert_eq!(
        RationalGram2 {
            aa: max,
            ab: zero,
            bb: q(2, 1)
        }
        .determinant(),
        Err(Error::Overflow)
    );
    assert_eq!(
        rational_ordered_minors(&[one; 2], &[max, zero], &b),
        Err(Error::Overflow)
    );
    assert_eq!(
        rational_nonnegative_gram_determinant(&[one], &[max], &[one]),
        Err(Error::Overflow)
    );
    // A single diagonal ordered minor is exactly zero even with large entries.
    assert_eq!(rational_ordered_minors(&[one], &[max], &[max]), Ok(zero));
    assert_eq!(
        rational_nonnegative_gram_determinant(&[zero, one], &a, &b),
        Ok(zero)
    );
}

#[test]
fn rational_energy_controls() {
    let (one, zero, max) = (Rational::ONE, Rational::ZERO, q(i64::MAX, 1));
    let min = q(i64::MIN, 1);
    let negative = q(-1, 1);
    assert_eq!(
        rational_weighted_square_sum(&[negative], &[q(2, 1)]),
        Ok(q(-4, 1))
    );
    assert_eq!(
        rational_weighted_positive_square_sum(&[negative], &[q(2, 1)]),
        Ok(q(-4, 1))
    );
    assert_eq!(
        rational_weighted_positive_square_sum(&[max], &[min]),
        Ok(zero)
    );
    assert_eq!(
        rational_weighted_square_sum(&[one], &[]),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        rational_weighted_positive_square_sum(&[one], &[]),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        rational_signed_energy(&[one], &[one], &[], zero),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        rational_weighted_square_sum(&[one], &[max]),
        Err(Error::Overflow)
    );
    assert_eq!(
        rational_weighted_positive_square_sum(&[one], &[max]),
        Err(Error::Overflow)
    );
    assert_eq!(
        rational_signed_energy(&[one], &[one], &[one], max),
        Err(Error::Overflow)
    );
    assert_eq!(rational_signed_energy(&[], &[], &[], min), Ok(zero));
    // A nonempty expansion evaluates all Gram entries, even when c is zero.
    assert_eq!(
        rational_signed_energy(&[one], &[zero], &[max], zero),
        Err(Error::Overflow)
    );
    assert_eq!(
        rational_signed_energy(&[one], &[one], &[one], negative),
        Ok(zero)
    );
}
