//! Exact shared polynomial fixtures and bounded-representation controls.
use riemann_encabulator::{basis, matrix::RationalMatrix, polynomial, rational::Rational, Error};
use std::collections::BTreeSet;

fn q(raw: &str) -> Rational {
    let (n, d) = raw.split_once('/').unwrap_or((raw, "1"));
    Rational::new(n.parse().unwrap(), d.parse().unwrap()).unwrap()
}

fn vecq(raw: &str) -> Vec<Rational> {
    if raw == "-" {
        Vec::new()
    } else {
        raw.split(',').map(q).collect()
    }
}

fn orders(raw: &str) -> Vec<usize> {
    if raw == "-" {
        Vec::new()
    } else {
        raw.split(',').map(|x| x.parse().unwrap()).collect()
    }
}

fn vtext(values: &[Rational]) -> String {
    if values.is_empty() {
        "-".to_owned()
    } else {
        values
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    }
}

fn case(op: &str, args: &[&str]) -> String {
    if op == "norm" {
        let (shape, raw) = args[0].split_once(':').unwrap();
        let dims = orders(shape);
        let data = vecq(raw);
        let mut matrix = RationalMatrix::new(dims[0], dims[1], &data).unwrap();
        if dims[2] == 1 {
            matrix = matrix.transpose();
        }
        return basis::coordinate_norm_squared(matrix, &vecq(args[1]))
            .unwrap()
            .to_string();
    }
    let a = vecq(args[0]);
    match op {
        "degree" => polynomial::degree(&a).map_or_else(|| "None".to_owned(), |d| d.to_string()),
        "evaluate" => polynomial::evaluate(&a, q(args[1])).unwrap().to_string(),
        "derivative_at" => {
            polynomial::evaluate_derivative(&a, args[1].parse().unwrap(), q(args[2]))
                .unwrap()
                .to_string()
        }
        "derivative" => {
            let mut out = vec![Rational::ONE; args[1].parse().unwrap()];
            polynomial::derivative_into(&a, &mut out).unwrap();
            vtext(&out)
        }
        "add" | "multiply" => {
            let b = vecq(args[1]);
            let mut out = vec![Rational::ONE; args[2].parse().unwrap()];
            if op == "add" {
                polynomial::add_into(&a, &b, &mut out).unwrap();
            } else {
                polynomial::multiply_into(&a, &b, &mut out).unwrap();
            }
            vtext(&out)
        }
        "interpolate" => {
            let values = vecq(args[1]);
            let mut out = vec![Rational::ONE; a.len()];
            let mut scratch = vec![Rational::ZERO; a.len()];
            polynomial::interpolate_into(&a, &values, &mut out, &mut scratch).unwrap();
            for (&x, &y) in a.iter().zip(&values) {
                assert_eq!(polynomial::evaluate(&out, x), Ok(y));
            }
            vtext(&out)
        }
        "constraints" => basis::check_polynomial_constraints(
            &a,
            &vecq(args[1]),
            &orders(args[2]),
            &vecq(args[3]),
        )
        .unwrap()
        .to_string(),
        _ => panic!("unknown polynomial fixture operation {op}"),
    }
}

#[test]
fn shared_polynomial_cases() {
    let mut ids = BTreeSet::new();
    for line in include_str!("fixtures/polynomial.tsv").lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 4);
        let id = fields[0];
        assert!(ids.insert(id), "duplicate case {id}");
        let args: Vec<_> = fields[2].split(';').collect();
        assert_eq!(case(fields[1], &args), fields[3], "case {id}");
        println!("RUST_REFERENCE_CASE {id}: PASS");
    }
    assert_eq!(ids.len(), 55);
}

#[test]
fn degree_controls() {
    let z = Rational::ZERO;
    let o = Rational::ONE;
    assert_eq!(polynomial::degree(&[]), None);
    assert_eq!(polynomial::degree(&[z, z, z]), None);
    assert_eq!(polynomial::degree(&[o, z, z]), Some(0));
    assert_eq!(polynomial::degree(&[z, z, o, z]), Some(2));
}

#[test]
fn evaluation_controls() {
    let max = Rational::from_integer(i64::MAX);
    let z = Rational::ZERO;
    assert_eq!(polynomial::evaluate(&[max, z, z], max), Ok(max));
    assert_eq!(polynomial::evaluate(&[z, z], max), Ok(z));
    assert_eq!(
        polynomial::evaluate(&[Rational::ONE, max], q("2")),
        Err(Error::Overflow)
    );
}

#[test]
fn derivative_value_controls() {
    let max = Rational::from_integer(i64::MAX);
    let z = Rational::ZERO;
    assert_eq!(
        polynomial::evaluate_derivative(&[max], usize::MAX, max),
        Ok(z)
    );
    assert_eq!(
        polynomial::evaluate_derivative(&[z, z, q("1/2")], 2, max),
        Ok(Rational::ONE)
    );
    assert_eq!(
        polynomial::evaluate_derivative(&[z, z, max], 1, z),
        Err(Error::Overflow)
    );
    assert_eq!(
        polynomial::evaluate_derivative(&[q("2"), q("3/4")], 0, q("-1")),
        polynomial::evaluate(&[q("2"), q("3/4")], q("-1"))
    );
}

#[test]
fn derivative_buffer_controls() {
    let z = Rational::ZERO;
    let o = Rational::ONE;
    let max = Rational::from_integer(i64::MAX);
    let mut out = [o; 1];
    assert_eq!(
        polynomial::derivative_into(&[z, o, o], &mut out),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(out, [o]);
    assert_eq!(polynomial::derivative_into(&[max, z], &mut []), Ok(()));
    assert_eq!(
        polynomial::derivative_into(&[z, o, max], &mut [z; 2]),
        Err(Error::Overflow)
    );
}

#[test]
fn addition_controls() {
    let z = Rational::ZERO;
    let o = Rational::ONE;
    let max = Rational::from_integer(i64::MAX);
    let mut out = [o; 1];
    assert_eq!(
        polynomial::add_into(&[o, o], &[o], &mut out),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(out, [o]);
    assert_eq!(polynomial::add_into(&[o], &[q("-1")], &mut out), Ok(()));
    assert_eq!(out, [z]);
    assert_eq!(
        polynomial::add_into(&[max], &[o], &mut out),
        Err(Error::Overflow)
    );
}

#[test]
fn multiplication_controls() {
    let z = Rational::ZERO;
    let o = Rational::ONE;
    let max = Rational::from_integer(i64::MAX);
    let mut out = [o; 1];
    assert_eq!(
        polynomial::multiply_into(&[o, o], &[o, o], &mut out),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(out, [o]);
    assert_eq!(polynomial::multiply_into(&[z, z], &[max], &mut []), Ok(()));
    assert_eq!(
        polynomial::multiply_into(&[max], &[q("2")], &mut out),
        Err(Error::Overflow)
    );
}

#[test]
fn interpolation_controls() {
    let o = Rational::ONE;
    let z = Rational::ZERO;
    let min = Rational::from_integer(i64::MIN);
    let max = Rational::from_integer(i64::MAX);
    let mut out = [o; 2];
    let mut scratch = [o; 2];
    assert_eq!(
        polynomial::interpolate_into(&[q("1/2"), q("2/4")], &[o, o], &mut out, &mut scratch),
        Err(Error::InvalidDomain)
    );
    assert_eq!(out, [o; 2]);
    assert_eq!(scratch, [o; 2]);
    assert_eq!(
        polynomial::interpolate_into(&[z, o], &[o], &mut out, &mut scratch),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        polynomial::interpolate_into(&[z, o], &[o, o], &mut out[..1], &mut scratch),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        polynomial::interpolate_into(&[z, o], &[o, o], &mut out, &mut scratch[..1]),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(out, [o; 2]);
    assert_eq!(scratch, [o; 2]);
    assert_eq!(
        polynomial::interpolate_into(&[min, max], &[z, z], &mut out, &mut scratch),
        Err(Error::Overflow)
    );
}

#[test]
fn constraint_controls() {
    let o = Rational::ONE;
    let z = Rational::ZERO;
    let max = Rational::from_integer(i64::MAX);
    assert_eq!(
        basis::check_polynomial_constraints(&[o], &[z], &[], &[o]),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        basis::check_polynomial_constraints(&[], &[], &[], &[]),
        Ok(true)
    );
    assert_eq!(
        basis::check_polynomial_constraints(&[o], &[z], &[0], &[z]),
        Ok(false)
    );
    // A failed earlier condition cannot hide a later arithmetic failure.
    assert_eq!(
        basis::check_polynomial_constraints(&[z, max], &[z, q("2")], &[0, 0], &[o, z]),
        Err(Error::Overflow)
    );
}

#[test]
fn metric_controls() {
    let o = Rational::ONE;
    let z = Rational::ZERO;
    let max = Rational::from_integer(i64::MAX);
    let empty = RationalMatrix::new(usize::MAX, 0, &[]).unwrap();
    assert_eq!(basis::coordinate_norm_squared(empty, &[]), Ok(z));
    let b = [o, o, z, o];
    let matrix = RationalMatrix::new(2, 2, &b).unwrap();
    assert_eq!(basis::coordinate_norm_squared(matrix, &[o, o]), Ok(q("5")));
    assert_eq!(
        basis::coordinate_norm_squared(matrix, &[o]),
        Err(Error::DimensionMismatch)
    );
    let dependent = [o, o, q("2"), q("2")];
    let dependent = RationalMatrix::new(2, 2, &dependent).unwrap();
    assert_eq!(
        basis::coordinate_norm_squared(dependent, &[o, q("-1")]),
        Ok(z)
    );
    let large = [max];
    let large = RationalMatrix::new(1, 1, &large).unwrap();
    assert_eq!(
        basis::coordinate_norm_squared(large, &[o]),
        Err(Error::Overflow)
    );
}
