//! Shared exact fixtures and boundary controls for ordinary matrix identities.
use riemann_encabulator::{block, matrix::RationalMatrix, rational::Rational, schur, Error};
use std::collections::BTreeSet;

fn q(raw: &str) -> Rational {
    let (n, d) = raw.split_once('/').unwrap_or((raw, "1"));
    Rational::new(n.parse().unwrap(), d.parse().unwrap()).unwrap()
}

struct OwnedMatrix {
    rows: usize,
    cols: usize,
    transposed: bool,
    data: Vec<Rational>,
}

impl OwnedMatrix {
    fn parse(raw: &str) -> Self {
        let (shape, data) = raw.split_once(':').unwrap();
        let dims: Vec<usize> = shape.split(',').map(|s| s.parse().unwrap()).collect();
        assert_eq!(dims.len(), 3);
        assert!(dims[2] <= 1);
        Self {
            rows: dims[0],
            cols: dims[1],
            transposed: dims[2] == 1,
            data: if data == "-" {
                Vec::new()
            } else {
                data.split(',').map(q).collect()
            },
        }
    }

    fn view(&self) -> RationalMatrix<'_> {
        let m = RationalMatrix::new(self.rows, self.cols, &self.data).unwrap();
        if self.transposed {
            m.transpose()
        } else {
            m
        }
    }
}

fn vector_text(out: &[Rational]) -> String {
    if out.is_empty() {
        "-".to_owned()
    } else {
        out.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    }
}

fn bool_text(result: Result<bool, Error>) -> String {
    match result {
        Ok(value) => value.to_string(),
        Err(err) => format!("{err:?}"),
    }
}

fn buffer_text(result: Result<(), Error>, out: &[Rational]) -> String {
    match result {
        Ok(()) => vector_text(out),
        Err(err) => {
            assert!(out.iter().all(|v| *v == Rational::ONE));
            format!("{err:?}")
        }
    }
}

fn fixture(op: &str, args: &[&str]) -> String {
    if op == "extract" {
        let matrix = OwnedMatrix::parse(args[0]);
        let dims: Vec<usize> = args[1].split(',').map(|s| s.parse().unwrap()).collect();
        assert_eq!(dims.len(), 4);
        let mut out = vec![Rational::ONE; args[2].parse().unwrap()];
        let result =
            block::extract_into(matrix.view(), dims[0], dims[1], dims[2], dims[3], &mut out);
        return buffer_text(result, &out);
    }
    let count = if op == "assemble" {
        args.len() - 1
    } else {
        args.len()
    };
    let matrices: Vec<_> = args[..count]
        .iter()
        .map(|s| OwnedMatrix::parse(s))
        .collect();
    let views: Vec<_> = matrices.iter().map(OwnedMatrix::view).collect();
    match op {
        "assemble" => {
            let mut out = vec![Rational::ONE; args[4].parse().unwrap()];
            let result = block::assemble(views[0], views[1], views[2], views[3], &mut out);
            buffer_text(result, &out)
        }
        "response" => bool_text(schur::check_response(views[0], views[1], views[2])),
        "schur" => bool_text(schur::check_schur_complement(
            views[0], views[1], views[2], views[3], views[4],
        )),
        _ => panic!("unknown block fixture operation {op}"),
    }
}

#[test]
fn shared_block_schur_cases() {
    let mut ids = BTreeSet::new();
    for line in include_str!("fixtures/block_schur.tsv").lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 4);
        let id = fields[0];
        assert!(ids.insert(id), "duplicate case {id}");
        let args: Vec<_> = fields[2].split(';').collect();
        assert_eq!(fixture(fields[1], &args), fields[3], "case {id}");
        println!("RUST_REFERENCE_CASE {id}: PASS");
    }
    assert_eq!(ids.len(), 40);
}

#[test]
fn assembly_boundary_controls() {
    let z = Rational::ZERO;
    let o = Rational::ONE;
    let a = RationalMatrix::new(1, 1, core::slice::from_ref(&o)).unwrap();
    let mut out = [z; 3];
    assert_eq!(
        block::assemble(a, a, a, a, &mut out),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(out, [z; 3]);
    let tall = RationalMatrix::new(usize::MAX, 0, &[]).unwrap();
    let short = RationalMatrix::new(1, 0, &[]).unwrap();
    let empty = RationalMatrix::new(0, 0, &[]).unwrap();
    assert_eq!(
        block::assemble(tall, tall, short, short, &mut []),
        Err(Error::Overflow)
    );
    assert_eq!(block::assemble(tall, tall, empty, empty, &mut []), Ok(()));
    assert_eq!(
        block::assemble(
            tall.transpose(),
            short.transpose(),
            tall.transpose(),
            short.transpose(),
            &mut []
        ),
        Err(Error::Overflow)
    );
    let wide = RationalMatrix::new(0, usize::MAX, &[]).unwrap();
    // Incompatible zero-area blocks still fail compatibility validation.
    let side = RationalMatrix::new(2, 0, &[]).unwrap();
    assert_eq!(
        block::assemble(side, side, empty, wide, &mut []),
        Err(Error::DimensionMismatch)
    );
}

#[test]
fn extraction_boundary_controls() {
    let o = Rational::ONE;
    let mut out = [o];
    let m = RationalMatrix::new(usize::MAX, 0, &[]).unwrap();
    assert_eq!(block::extract_into(m, 0, 0, usize::MAX, 0, &mut []), Ok(()));
    assert_eq!(
        block::extract_into(m, usize::MAX, 0, 1, 0, &mut out),
        Err(Error::Overflow)
    );
    assert_eq!(
        block::extract_into(m, 0, 1, 0, 0, &mut out),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(out, [o]);
    assert_eq!(
        block::extract_into(m.transpose(), 0, usize::MAX, 0, 1, &mut out),
        Err(Error::Overflow)
    );
    assert_eq!(out, [o]);
}

#[test]
fn response_boundary_controls() {
    let o = Rational::ONE;
    let z = Rational::ZERO;
    let max = Rational::from_integer(i64::MAX);
    let a_data = [o, z, z, max];
    let x_data = [o, q("2")];
    let b_data = [z, z];
    let a = RationalMatrix::new(2, 2, &a_data).unwrap();
    let x = RationalMatrix::new(2, 1, &x_data).unwrap();
    let b = RationalMatrix::new(2, 1, &b_data).unwrap();
    // The first equation is false but the second overflows: errors are not false.
    assert_eq!(schur::check_response(a, b, x), Err(Error::Overflow));
    let tall = RationalMatrix::new(usize::MAX, 0, &[]).unwrap();
    let empty = RationalMatrix::new(0, 0, &[]).unwrap();
    assert_eq!(schur::check_response(tall, tall, empty), Ok(true));
}

#[test]
fn schur_boundary_controls() {
    let z = Rational::ZERO;
    let o = Rational::ONE;
    let max = Rational::from_integer(i64::MAX);
    let a = RationalMatrix::new(1, 1, core::slice::from_ref(&o)).unwrap();
    let b = RationalMatrix::new(1, 1, core::slice::from_ref(&max)).unwrap();
    let d = RationalMatrix::new(1, 1, core::slice::from_ref(&z)).unwrap();
    // Response equality succeeds but B^T X cannot be represented.
    assert_eq!(
        schur::check_schur_complement(a, b, d, b, d),
        Err(Error::Overflow)
    );
    let bad_data = [o, o, z, o];
    let bad = RationalMatrix::new(2, 2, &bad_data).unwrap();
    let empty = RationalMatrix::new(0, 0, &[]).unwrap();
    let blank = RationalMatrix::new(0, 2, &[]).unwrap();
    assert_eq!(
        schur::check_schur_complement(empty, blank, bad, blank, bad),
        Err(Error::InvalidDomain)
    );
    assert_eq!(
        schur::check_schur_complement(a, a, d, a, empty),
        Err(Error::DimensionMismatch)
    );
}

#[test]
fn nonorthogonal_coordinate_identity_example() {
    // A change of coordinates is a congruence for a quadratic form, not similarity.
    // These are supplied small exact matrices, not a basis construction or solver.
    let t = OwnedMatrix::parse("2,2,0:1,1,0,1");
    let inv = OwnedMatrix::parse("2,2,0:1,-1,0,1");
    let a = OwnedMatrix::parse("2,2,0:2,1,1,2");
    let at = OwnedMatrix::parse("2,2,0:2,3,1,3");
    let congruence = OwnedMatrix::parse("2,2,0:2,3,3,6");
    let similarity = OwnedMatrix::parse("2,2,0:1,0,1,3");
    assert_eq!(
        schur::check_response(a.view(), at.view(), t.view()),
        Ok(true)
    );
    assert_eq!(
        schur::check_response(t.view().transpose(), congruence.view(), at.view()),
        Ok(true)
    );
    assert_eq!(
        schur::check_response(inv.view(), similarity.view(), at.view()),
        Ok(true)
    );
    assert_ne!(congruence.data, similarity.data);
}
