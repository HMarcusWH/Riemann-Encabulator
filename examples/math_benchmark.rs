//! Fixed mathematical examples, with correctness-checked host timings.
#![forbid(unsafe_code)]

use riemann_encabulator::{
    block,
    certificate::{self, Verdict},
    matrix::RationalMatrix,
    polynomial,
    rational::Rational,
    tree::{self, Node},
    Error,
};
use std::{hint::black_box, mem::size_of_val, time::Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Value {
    Scalar(Rational),
    Pair([Rational; 2]),
    Triple([Rational; 3]),
    Quad([Rational; 4]),
    Certificate(Verdict),
}

fn vector_text(values: &[Rational]) -> String {
    values
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn result_text(result: Result<Value, Error>) -> String {
    match result {
        Ok(Value::Scalar(v)) => v.to_string(),
        Ok(Value::Pair(v)) => vector_text(&v),
        Ok(Value::Triple(v)) => vector_text(&v),
        Ok(Value::Quad(v)) => vector_text(&v),
        Ok(Value::Certificate(v)) => format!("{v:?}"),
        Err(e) => format!("{e:?}"),
    }
}

struct Workload<'a> {
    case: &'a str,
    dimensions: &'a str,
    setup_ns: u128,
    caller_bytes: usize,
}

struct Mode {
    batches: usize,
    iterations: usize,
}

fn check_and_measure(
    mode: &Mode,
    workload: Workload<'_>,
    mut operation: impl FnMut() -> Result<Value, Error>,
) {
    let mut matched = include_str!("../tests/fixtures/benchmark.tsv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .filter_map(|line| line.split_once('\t'))
        .filter(|(id, _)| *id == workload.case);
    let (_, rest) = matched.next().expect("missing benchmark reference");
    assert!(matched.next().is_none(), "duplicate benchmark reference");
    let (dims, expected) = rest.split_once('\t').expect("reference fields");
    assert_eq!(dims, workload.dimensions);
    // Check the exact independently specified answer before accepting any timing.
    let preflight = operation();
    assert_eq!(result_text(preflight), expected);
    for batch in 0..mode.batches {
        let start = Instant::now();
        let mut accepted = 0usize;
        let mut rejected = 0usize;
        for _ in 0..mode.iterations {
            let result = black_box(operation());
            assert_eq!(result, black_box(preflight));
            if result.is_ok() {
                accepted += 1;
            } else {
                rejected += 1;
            }
        }
        let elapsed_ns = start.elapsed().as_nanos();
        println!(
            "BENCHMARK\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            workload.case,
            workload.dimensions,
            batch,
            mode.iterations,
            accepted,
            rejected,
            workload.setup_ns,
            elapsed_ns,
            workload.caller_bytes,
            expected
        );
    }
}

fn main() -> Result<(), Error> {
    let mode = match std::env::args().nth(1).as_deref() {
        None | Some("--smoke") => Mode {
            batches: 1,
            iterations: 1,
        },
        Some("--measure") => Mode {
            batches: 3,
            iterations: 1_000,
        },
        Some(_) => panic!("use --smoke or --measure"),
    };
    let q = Rational::from_integer;

    let start = Instant::now();
    let a = Rational::new(1, 2)?;
    let b = Rational::new(1, 3)?;
    check_and_measure(
        &mode,
        Workload {
            case: "rational_add",
            dimensions: "2 scalars",
            setup_ns: start.elapsed().as_nanos(),
            caller_bytes: 0,
        },
        || {
            black_box(a).checked_add(black_box(b)).map(Value::Scalar)
        },
    );
    let start = Instant::now();
    let zero = Rational::ZERO;
    check_and_measure(
        &mode,
        Workload {
            case: "rational_reject",
            dimensions: "2 scalars",
            setup_ns: start.elapsed().as_nanos(),
            caller_bytes: 0,
        },
        || {
            black_box(a).checked_div(black_box(zero)).map(Value::Scalar)
        },
    );

    let start = Instant::now();
    let a_data = [1, 2, 3, 4].map(q);
    let b_data = [2, 0, 1, 3].map(q);
    let a = RationalMatrix::new(2, 2, &a_data)?;
    let b = RationalMatrix::new(2, 2, &b_data)?;
    let mut output = [Rational::ZERO; 4];
    check_and_measure(
        &mode,
        Workload {
            case: "matrix_product",
            dimensions: "2x2",
            setup_ns: start.elapsed().as_nanos(),
            caller_bytes: size_of_val(&output),
        },
        || {
            black_box(a).mul_into(black_box(b), &mut output)?;
            Ok(Value::Quad(output))
        },
    );
    let start = Instant::now();
    let x = [1, -1].map(q);
    check_and_measure(
        &mode,
        Workload {
            case: "matrix_quadratic",
            dimensions: "2x2",
            setup_ns: start.elapsed().as_nanos(),
            caller_bytes: 0,
        },
        || {
            black_box(a).quadratic(black_box(&x)).map(Value::Scalar)
        },
    );

    let start = Instant::now();
    let coefficients = [1, -2, 3].map(q);
    let point = q(2);
    check_and_measure(
        &mode,
        Workload {
            case: "polynomial_evaluate",
            dimensions: "degree 2",
            setup_ns: start.elapsed().as_nanos(),
            caller_bytes: 0,
        },
        || {
            polynomial::evaluate(black_box(&coefficients), black_box(point)).map(Value::Scalar)
        },
    );
    let start = Instant::now();
    let nodes = [-1, 0, 2].map(q);
    let samples = [6, 1, 9].map(q);
    let mut coefficients = [Rational::ZERO; 3];
    let mut scratch = [Rational::ZERO; 3];
    check_and_measure(
        &mode,
        Workload {
            case: "polynomial_interpolate",
            dimensions: "3 distinct nodes",
            setup_ns: start.elapsed().as_nanos(),
            caller_bytes: size_of_val(&coefficients) + size_of_val(&scratch),
        },
        || {
            polynomial::interpolate_into(
                black_box(&nodes),
                black_box(&samples),
                &mut coefficients,
                &mut scratch,
            )?;
            Ok(Value::Triple(coefficients))
        },
    );

    let start = Instant::now();
    let matrix_data = [5, 2, 2, 5].map(q);
    let factor_data = [Rational::ONE; 4];
    let matrix = RationalMatrix::new(2, 2, &matrix_data)?;
    let factor = RationalMatrix::new(2, 2, &factor_data)?;
    let shift = q(3);
    check_and_measure(
        &mode,
        Workload {
            case: "certificate",
            dimensions: "2x2 factor",
            setup_ns: start.elapsed().as_nanos(),
            caller_bytes: 0,
        },
        || {
            certificate::verify_rational_positive_factor(
                black_box(matrix),
                black_box(factor),
                black_box(shift),
            )
            .map(Value::Certificate)
        },
    );

    let start = Instant::now();
    let parts = [1, 2, 3, 4].map(q);
    let a1 = RationalMatrix::new(1, 1, &parts[0..1])?;
    let b1 = RationalMatrix::new(1, 1, &parts[1..2])?;
    let c1 = RationalMatrix::new(1, 1, &parts[2..3])?;
    let d1 = RationalMatrix::new(1, 1, &parts[3..4])?;
    let mut output = [Rational::ZERO; 4];
    check_and_measure(
        &mode,
        Workload {
            case: "block_assemble",
            dimensions: "four 1x1 blocks",
            setup_ns: start.elapsed().as_nanos(),
            caller_bytes: size_of_val(&output),
        },
        || {
            block::assemble(black_box(a1), black_box(b1), black_box(c1), black_box(d1), &mut output)?;
            Ok(Value::Quad(output))
        },
    );
    let start = Instant::now();
    let mut extracted = [Rational::ZERO; 2];
    check_and_measure(
        &mode,
        Workload {
            case: "block_extract",
            dimensions: "2x1 from 2x2",
            setup_ns: start.elapsed().as_nanos(),
            caller_bytes: size_of_val(&extracted),
        },
        || {
            block::extract_into(black_box(a), 0, 1, 2, 1, &mut extracted)?;
            Ok(Value::Pair(extracted))
        },
    );

    let start = Instant::now();
    let tree_nodes = [
        Node::Fork {
            cost: q(2),
            left: 1,
            right: 2,
        },
        Node::Leaf(q(1)),
        Node::Leaf(q(3)),
    ];
    let mut depths = [0; 3];
    let mut values = [Rational::ZERO; 3];
    check_and_measure(
        &mode,
        Workload {
            case: "finite_tree_value",
            dimensions: "3 static nodes",
            setup_ns: start.elapsed().as_nanos(),
            caller_bytes: size_of_val(&depths) + size_of_val(&values),
        },
        || {
            tree::value(black_box(&tree_nodes), 0, &mut depths, &mut values).map(Value::Scalar)
        },
    );
    Ok(())
}
