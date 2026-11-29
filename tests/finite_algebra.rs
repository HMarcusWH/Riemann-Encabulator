use riemann_encabulator::{
    certificate::{verify_nonpositive_witness, verify_positive_factor, Verdict},
    energy, gram,
    matrix::Matrix,
    numeric, Error,
};

#[test]
fn shared_exact_gram_fixtures() {
    for line in include_str!("fixtures/weighted_gram.tsv").lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let values: Vec<i64> = line
            .split_whitespace()
            .map(|field| field.parse().expect("integer fixture"))
            .collect();
        assert_eq!(values.len(), 10);
        let g = gram::weighted_gram(&values[0..2], &values[2..4], &values[4..6]).unwrap();
        assert_eq!(g.aa, i128::from(values[6]));
        assert_eq!(g.ab, i128::from(values[7]));
        assert_eq!(g.bb, i128::from(values[8]));
        assert_eq!(g.determinant().unwrap(), i128::from(values[9]));
    }
}

#[test]
fn finite_sums_and_empty_inputs() {
    assert_eq!(numeric::dot(&[1, 2], &[3, 4]), Ok(11));
    assert_eq!(numeric::dot(&[], &[]), Ok(0));
    assert_eq!(energy::weighted_square_sum(&[2, 3], &[-2, 1]), Ok(11));
    assert_eq!(
        energy::weighted_positive_square_sum(&[2, 3], &[-2, 1]),
        Ok(3)
    );
    assert_eq!(energy::weighted_positive_square_sum(&[-2], &[3]), Ok(-18));
}

#[test]
fn exact_factor_and_witness_checks() {
    let a = Matrix::new(2, 2, &[5, 2, 2, 5]).unwrap();
    let r = Matrix::new(2, 2, &[1, 1, 1, 1]).unwrap();
    assert_eq!(verify_positive_factor(a, r, 3), Ok(Verdict::Certified));
    assert_eq!(
        verify_nonpositive_witness(a, &[1, -1]),
        Ok(Verdict::Inconclusive)
    );
    let indefinite = Matrix::new(2, 2, &[1, 0, 0, -1]).unwrap();
    assert_eq!(
        verify_nonpositive_witness(indefinite, &[0, 1]),
        Ok(Verdict::Refuted)
    );
}

#[test]
fn strict_boundary_and_zero_column_factor() {
    let zero = Matrix::new(1, 1, &[0]).unwrap();
    let empty_factor = Matrix::new(1, 0, &[]).unwrap();
    assert_eq!(
        verify_positive_factor(zero, empty_factor, 1),
        Ok(Verdict::Inconclusive)
    );
    assert_eq!(verify_nonpositive_witness(zero, &[1]), Ok(Verdict::Refuted));
    let one = Matrix::new(1, 1, &[1]).unwrap();
    assert_eq!(
        verify_positive_factor(one, empty_factor, 1),
        Ok(Verdict::Certified)
    );
}

#[test]
fn invalid_domains_and_dimensions() {
    assert_eq!(
        Matrix::new(2, 2, &[1, 2, 3]).unwrap_err(),
        Error::DimensionMismatch
    );
    assert_eq!(
        Matrix::new(usize::MAX, 2, &[]).unwrap_err(),
        Error::Overflow
    );
    assert_eq!(numeric::dot(&[1], &[]), Err(Error::DimensionMismatch));
    assert_eq!(
        energy::weighted_positive_square_sum(&[1], &[]),
        Err(Error::DimensionMismatch)
    );
    let a = Matrix::new(1, 1, &[1]).unwrap();
    assert_eq!(a.get(1, 0), None);
    assert_eq!(a.row(1), None);
    assert_eq!(
        verify_positive_factor(a, a, 0),
        Err(Error::InvalidDomain)
    );
    assert_eq!(
        verify_nonpositive_witness(a, &[0]),
        Err(Error::InvalidDomain)
    );
    let nonsymmetric = Matrix::new(2, 2, &[1, 1, 0, 1]).unwrap();
    assert_eq!(
        verify_nonpositive_witness(nonsymmetric, &[1, 1]),
        Err(Error::InvalidDomain)
    );
    let empty = Matrix::new(0, 0, &[]).unwrap();
    assert_eq!(
        verify_positive_factor(empty, empty, 1),
        Err(Error::InvalidDomain)
    );
}

#[test]
fn overflow_is_not_a_certificate() {
    assert_eq!(numeric::add(i128::MAX, 1), Err(Error::Overflow));
    assert_eq!(
        numeric::dot(&[i64::MIN, i64::MIN], &[i64::MIN, i64::MIN]),
        Err(Error::Overflow)
    );
    assert_eq!(
        energy::weighted_square_sum(&[i64::MAX], &[i64::MAX]),
        Err(Error::Overflow)
    );
    let a = Matrix::new(1, 1, &[0]).unwrap();
    let r = Matrix::new(1, 1, &[i64::MIN]).unwrap();
    assert_eq!(verify_positive_factor(a, r, 1), Err(Error::Overflow));
}
