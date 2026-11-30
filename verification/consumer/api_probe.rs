//! Independent external-crate compile-time interface probes.
//! Static instantiation checks nominal types and argument/return shapes;
//! Rustdoc retains lifetime metadata for review.
use riemann_encabulator::{Error, certificate::Verdict, gram::{Gram2, RationalGram2}, interval::Interval, matrix::{Matrix, RationalMatrix}, rational::Rational, tree::Node};

#[test]
fn exported_signatures() {
    // API_SIGNATURE riemann_encabulator::basis::check_polynomial_constraints
    let _: fn(&[Rational], &[Rational], &[usize], &[Rational]) -> Result<bool,Error> = riemann_encabulator::basis::check_polynomial_constraints;
    // API_SIGNATURE riemann_encabulator::basis::coordinate_norm_squared
    let _: fn(RationalMatrix<'static>, &[Rational]) -> Result<Rational,Error> = riemann_encabulator::basis::coordinate_norm_squared;
    // API_SIGNATURE riemann_encabulator::block::assemble
    let _: fn(RationalMatrix<'static>, RationalMatrix<'static>, RationalMatrix<'static>, RationalMatrix<'static>, &mut [Rational]) -> Result<(),Error> = riemann_encabulator::block::assemble;
    // API_SIGNATURE riemann_encabulator::block::extract_into
    let _: fn(RationalMatrix<'static>, usize, usize, usize, usize, &mut [Rational]) -> Result<(),Error> = riemann_encabulator::block::extract_into;
    // API_SIGNATURE riemann_encabulator::certificate::verify_nonpositive_witness
    let _: fn(Matrix<'static>, &[i64]) -> Result<Verdict,Error> = riemann_encabulator::certificate::verify_nonpositive_witness;
    // API_SIGNATURE riemann_encabulator::certificate::verify_positive_factor
    let _: fn(Matrix<'static>, Matrix<'static>, i64) -> Result<Verdict,Error> = riemann_encabulator::certificate::verify_positive_factor;
    // API_SIGNATURE riemann_encabulator::certificate::verify_rational_nonpositive_witness
    let _: fn(RationalMatrix<'static>, &[Rational]) -> Result<Verdict,Error> = riemann_encabulator::certificate::verify_rational_nonpositive_witness;
    // API_SIGNATURE riemann_encabulator::certificate::verify_rational_positive_factor
    let _: fn(RationalMatrix<'static>, RationalMatrix<'static>, Rational) -> Result<Verdict,Error> = riemann_encabulator::certificate::verify_rational_positive_factor;
    // API_SIGNATURE riemann_encabulator::energy::rational_signed_energy
    let _: fn(&[Rational], &[Rational], &[Rational], Rational) -> Result<Rational,Error> = riemann_encabulator::energy::rational_signed_energy;
    // API_SIGNATURE riemann_encabulator::energy::rational_weighted_positive_square_sum
    let _: fn(&[Rational], &[Rational]) -> Result<Rational,Error> = riemann_encabulator::energy::rational_weighted_positive_square_sum;
    // API_SIGNATURE riemann_encabulator::energy::rational_weighted_square_sum
    let _: fn(&[Rational], &[Rational]) -> Result<Rational,Error> = riemann_encabulator::energy::rational_weighted_square_sum;
    // API_SIGNATURE riemann_encabulator::energy::weighted_positive_square_sum
    let _: fn(&[i64], &[i64]) -> Result<i128,Error> = riemann_encabulator::energy::weighted_positive_square_sum;
    // API_SIGNATURE riemann_encabulator::energy::weighted_square_sum
    let _: fn(&[i64], &[i64]) -> Result<i128,Error> = riemann_encabulator::energy::weighted_square_sum;
    // API_SIGNATURE riemann_encabulator::gram::Gram2::determinant
    let _: fn(Gram2) -> Result<i128,Error> = riemann_encabulator::gram::Gram2::determinant;
    // API_SIGNATURE riemann_encabulator::gram::RationalGram2::determinant
    let _: fn(RationalGram2) -> Result<Rational,Error> = riemann_encabulator::gram::RationalGram2::determinant;
    // API_SIGNATURE riemann_encabulator::gram::rational_nonnegative_gram_determinant
    let _: fn(&[Rational], &[Rational], &[Rational]) -> Result<Rational,Error> = riemann_encabulator::gram::rational_nonnegative_gram_determinant;
    // API_SIGNATURE riemann_encabulator::gram::rational_ordered_minors
    let _: fn(&[Rational], &[Rational], &[Rational]) -> Result<Rational,Error> = riemann_encabulator::gram::rational_ordered_minors;
    // API_SIGNATURE riemann_encabulator::gram::rational_weighted_gram
    let _: fn(&[Rational], &[Rational], &[Rational]) -> Result<RationalGram2,Error> = riemann_encabulator::gram::rational_weighted_gram;
    // API_SIGNATURE riemann_encabulator::gram::rational_weighted_inner_product
    let _: fn(&[Rational], &[Rational], &[Rational]) -> Result<Rational,Error> = riemann_encabulator::gram::rational_weighted_inner_product;
    // API_SIGNATURE riemann_encabulator::gram::weighted_gram
    let _: fn(&[i64], &[i64], &[i64]) -> Result<Gram2,Error> = riemann_encabulator::gram::weighted_gram;
    // API_SIGNATURE riemann_encabulator::gram::weighted_inner_product
    let _: fn(&[i64], &[i64], &[i64]) -> Result<i128,Error> = riemann_encabulator::gram::weighted_inner_product;
    // API_SIGNATURE riemann_encabulator::interval::Interval::checked_add
    let _: fn(Interval, Interval) -> Result<Interval,Error> = riemann_encabulator::interval::Interval::checked_add;
    // API_SIGNATURE riemann_encabulator::interval::Interval::checked_div
    let _: fn(Interval, Interval) -> Result<Interval,Error> = riemann_encabulator::interval::Interval::checked_div;
    // API_SIGNATURE riemann_encabulator::interval::Interval::checked_mul
    let _: fn(Interval, Interval) -> Result<Interval,Error> = riemann_encabulator::interval::Interval::checked_mul;
    // API_SIGNATURE riemann_encabulator::interval::Interval::checked_sub
    let _: fn(Interval, Interval) -> Result<Interval,Error> = riemann_encabulator::interval::Interval::checked_sub;
    // API_SIGNATURE riemann_encabulator::interval::Interval::contains
    let _: fn(Interval, Rational) -> bool = riemann_encabulator::interval::Interval::contains;
    // API_SIGNATURE riemann_encabulator::interval::Interval::lower
    let _: fn(Interval) -> Rational = riemann_encabulator::interval::Interval::lower;
    // API_SIGNATURE riemann_encabulator::interval::Interval::new
    let _: fn(Rational, Rational) -> Result<Interval,Error> = riemann_encabulator::interval::Interval::new;
    // API_SIGNATURE riemann_encabulator::interval::Interval::point
    let _: fn(Rational) -> Interval = riemann_encabulator::interval::Interval::point;
    // API_SIGNATURE riemann_encabulator::interval::Interval::upper
    let _: fn(Interval) -> Rational = riemann_encabulator::interval::Interval::upper;
    // API_SIGNATURE riemann_encabulator::matrix::Matrix::cols
    let _: fn(Matrix<'static>) -> usize = riemann_encabulator::matrix::Matrix::<'static>::cols;
    // API_SIGNATURE riemann_encabulator::matrix::Matrix::get
    let _: fn(Matrix<'static>, usize, usize) -> Option<i64> = riemann_encabulator::matrix::Matrix::<'static>::get;
    // API_SIGNATURE riemann_encabulator::matrix::Matrix::is_symmetric
    let _: fn(Matrix<'static>) -> bool = riemann_encabulator::matrix::Matrix::<'static>::is_symmetric;
    // API_SIGNATURE riemann_encabulator::matrix::Matrix::new
    let _: fn(usize, usize, &'static [i64]) -> Result<Matrix<'static>,Error> = riemann_encabulator::matrix::Matrix::<'static>::new;
    // API_SIGNATURE riemann_encabulator::matrix::Matrix::quadratic
    let _: fn(Matrix<'static>, &[i64]) -> Result<i128,Error> = riemann_encabulator::matrix::Matrix::<'static>::quadratic;
    // API_SIGNATURE riemann_encabulator::matrix::Matrix::row
    let _: fn(Matrix<'static>, usize) -> Option<&'static [i64]> = riemann_encabulator::matrix::Matrix::<'static>::row;
    // API_SIGNATURE riemann_encabulator::matrix::Matrix::rows
    let _: fn(Matrix<'static>) -> usize = riemann_encabulator::matrix::Matrix::<'static>::rows;
    // API_SIGNATURE riemann_encabulator::matrix::RationalMatrix::cols
    let _: fn(RationalMatrix<'static>) -> usize = riemann_encabulator::matrix::RationalMatrix::<'static>::cols;
    // API_SIGNATURE riemann_encabulator::matrix::RationalMatrix::get
    let _: fn(RationalMatrix<'static>, usize, usize) -> Option<Rational> = riemann_encabulator::matrix::RationalMatrix::<'static>::get;
    // API_SIGNATURE riemann_encabulator::matrix::RationalMatrix::is_symmetric
    let _: fn(RationalMatrix<'static>) -> bool = riemann_encabulator::matrix::RationalMatrix::<'static>::is_symmetric;
    // API_SIGNATURE riemann_encabulator::matrix::RationalMatrix::mul_into
    let _: fn(RationalMatrix<'static>, RationalMatrix<'static>, &mut [Rational]) -> Result<(),Error> = riemann_encabulator::matrix::RationalMatrix::<'static>::mul_into;
    // API_SIGNATURE riemann_encabulator::matrix::RationalMatrix::new
    let _: fn(usize, usize, &'static [Rational]) -> Result<RationalMatrix<'static>,Error> = riemann_encabulator::matrix::RationalMatrix::<'static>::new;
    // API_SIGNATURE riemann_encabulator::matrix::RationalMatrix::quadratic
    let _: fn(RationalMatrix<'static>, &[Rational]) -> Result<Rational,Error> = riemann_encabulator::matrix::RationalMatrix::<'static>::quadratic;
    // API_SIGNATURE riemann_encabulator::matrix::RationalMatrix::rows
    let _: fn(RationalMatrix<'static>) -> usize = riemann_encabulator::matrix::RationalMatrix::<'static>::rows;
    // API_SIGNATURE riemann_encabulator::matrix::RationalMatrix::transpose
    let _: fn(RationalMatrix<'static>) -> RationalMatrix<'static> = riemann_encabulator::matrix::RationalMatrix::<'static>::transpose;
    // API_SIGNATURE riemann_encabulator::numeric::add
    let _: fn(i128, i128) -> Result<i128,Error> = riemann_encabulator::numeric::add;
    // API_SIGNATURE riemann_encabulator::numeric::dot
    let _: fn(&[i64], &[i64]) -> Result<i128,Error> = riemann_encabulator::numeric::dot;
    // API_SIGNATURE riemann_encabulator::numeric::mul
    let _: fn(i128, i128) -> Result<i128,Error> = riemann_encabulator::numeric::mul;
    // API_SIGNATURE riemann_encabulator::numeric::rational_dot
    let _: fn(&[Rational], &[Rational]) -> Result<Rational,Error> = riemann_encabulator::numeric::rational_dot;
    // API_SIGNATURE riemann_encabulator::numeric::square
    let _: fn(i128) -> Result<i128,Error> = riemann_encabulator::numeric::square;
    // API_SIGNATURE riemann_encabulator::numeric::sub
    let _: fn(i128, i128) -> Result<i128,Error> = riemann_encabulator::numeric::sub;
    // API_SIGNATURE riemann_encabulator::polynomial::add_into
    let _: fn(&[Rational], &[Rational], &mut [Rational]) -> Result<(),Error> = riemann_encabulator::polynomial::add_into;
    // API_SIGNATURE riemann_encabulator::polynomial::degree
    let _: fn(&[Rational]) -> Option<usize> = riemann_encabulator::polynomial::degree;
    // API_SIGNATURE riemann_encabulator::polynomial::derivative_into
    let _: fn(&[Rational], &mut [Rational]) -> Result<(),Error> = riemann_encabulator::polynomial::derivative_into;
    // API_SIGNATURE riemann_encabulator::polynomial::evaluate
    let _: fn(&[Rational], Rational) -> Result<Rational,Error> = riemann_encabulator::polynomial::evaluate;
    // API_SIGNATURE riemann_encabulator::polynomial::evaluate_derivative
    let _: fn(&[Rational], usize, Rational) -> Result<Rational,Error> = riemann_encabulator::polynomial::evaluate_derivative;
    // API_SIGNATURE riemann_encabulator::polynomial::interpolate_into
    let _: fn(&[Rational], &[Rational], &mut [Rational], &mut [Rational]) -> Result<(),Error> = riemann_encabulator::polynomial::interpolate_into;
    // API_SIGNATURE riemann_encabulator::polynomial::multiply_into
    let _: fn(&[Rational], &[Rational], &mut [Rational]) -> Result<(),Error> = riemann_encabulator::polynomial::multiply_into;
    // API_SIGNATURE riemann_encabulator::rational::Rational::checked_add
    let _: fn(Rational, Rational) -> Result<Rational,Error> = riemann_encabulator::rational::Rational::checked_add;
    // API_SIGNATURE riemann_encabulator::rational::Rational::checked_div
    let _: fn(Rational, Rational) -> Result<Rational,Error> = riemann_encabulator::rational::Rational::checked_div;
    // API_SIGNATURE riemann_encabulator::rational::Rational::checked_mul
    let _: fn(Rational, Rational) -> Result<Rational,Error> = riemann_encabulator::rational::Rational::checked_mul;
    // API_SIGNATURE riemann_encabulator::rational::Rational::checked_neg
    let _: fn(Rational) -> Result<Rational,Error> = riemann_encabulator::rational::Rational::checked_neg;
    // API_SIGNATURE riemann_encabulator::rational::Rational::checked_sub
    let _: fn(Rational, Rational) -> Result<Rational,Error> = riemann_encabulator::rational::Rational::checked_sub;
    // API_SIGNATURE riemann_encabulator::rational::Rational::denominator
    let _: fn(Rational) -> i64 = riemann_encabulator::rational::Rational::denominator;
    // API_SIGNATURE riemann_encabulator::rational::Rational::from_integer
    let _: fn(i64) -> Rational = riemann_encabulator::rational::Rational::from_integer;
    // API_SIGNATURE riemann_encabulator::rational::Rational::new
    let _: fn(i64, i64) -> Result<Rational,Error> = riemann_encabulator::rational::Rational::new;
    // API_SIGNATURE riemann_encabulator::rational::Rational::numerator
    let _: fn(Rational) -> i64 = riemann_encabulator::rational::Rational::numerator;
    // API_SIGNATURE riemann_encabulator::schur::check_response
    let _: fn(RationalMatrix<'static>, RationalMatrix<'static>, RationalMatrix<'static>) -> Result<bool,Error> = riemann_encabulator::schur::check_response;
    // API_SIGNATURE riemann_encabulator::schur::check_schur_complement
    let _: fn(RationalMatrix<'static>, RationalMatrix<'static>, RationalMatrix<'static>, RationalMatrix<'static>, RationalMatrix<'static>) -> Result<bool,Error> = riemann_encabulator::schur::check_schur_complement;
    // API_SIGNATURE riemann_encabulator::tree::can_cover
    let _: fn(&[Node], Rational, usize, &mut [usize], &mut [Rational]) -> Result<bool,Error> = riemann_encabulator::tree::can_cover;
    // API_SIGNATURE riemann_encabulator::tree::has_high_path
    let _: fn(&[Node], Rational, usize, &mut [usize], &mut [Rational]) -> Result<bool,Error> = riemann_encabulator::tree::has_high_path;
    // API_SIGNATURE riemann_encabulator::tree::validate
    let _: fn(&[Node], &mut [usize]) -> Result<(),Error> = riemann_encabulator::tree::validate;
    // API_SIGNATURE riemann_encabulator::tree::value
    let _: fn(&[Node], usize, &mut [usize], &mut [Rational]) -> Result<Rational,Error> = riemann_encabulator::tree::value;
    let _: Rational = Rational::ZERO;
    let _: Rational = Rational::ONE;
}

#[test]
fn exported_traits() {
    // API_TRAIT riemann_encabulator::certificate::Verdict [Clone]
    { fn check<T: core::clone::Clone>() {} check::<riemann_encabulator::certificate::Verdict>(); }
    // API_TRAIT riemann_encabulator::certificate::Verdict [Copy]
    { fn check<T: core::marker::Copy>() {} check::<riemann_encabulator::certificate::Verdict>(); }
    // API_TRAIT riemann_encabulator::certificate::Verdict [Debug]
    { fn check<T: core::fmt::Debug>() {} check::<riemann_encabulator::certificate::Verdict>(); }
    // API_TRAIT riemann_encabulator::certificate::Verdict [Eq]
    { fn check<T: core::cmp::Eq>() {} check::<riemann_encabulator::certificate::Verdict>(); }
    // API_TRAIT riemann_encabulator::certificate::Verdict [PartialEq]
    { fn check<T: core::cmp::PartialEq>() {} check::<riemann_encabulator::certificate::Verdict>(); }
    // API_TRAIT riemann_encabulator::Error [Clone]
    { fn check<T: core::clone::Clone>() {} check::<riemann_encabulator::Error>(); }
    // API_TRAIT riemann_encabulator::Error [Copy]
    { fn check<T: core::marker::Copy>() {} check::<riemann_encabulator::Error>(); }
    // API_TRAIT riemann_encabulator::Error [core::error::Error]
    { fn check<T: core::error::Error>() {} check::<riemann_encabulator::Error>(); }
    // API_TRAIT riemann_encabulator::Error [core::fmt::Display]
    { fn check<T: core::fmt::Display>() {} check::<riemann_encabulator::Error>(); }
    // API_TRAIT riemann_encabulator::Error [Debug]
    { fn check<T: core::fmt::Debug>() {} check::<riemann_encabulator::Error>(); }
    // API_TRAIT riemann_encabulator::Error [Eq]
    { fn check<T: core::cmp::Eq>() {} check::<riemann_encabulator::Error>(); }
    // API_TRAIT riemann_encabulator::Error [PartialEq]
    { fn check<T: core::cmp::PartialEq>() {} check::<riemann_encabulator::Error>(); }
    // API_TRAIT riemann_encabulator::gram::Gram2 [Clone]
    { fn check<T: core::clone::Clone>() {} check::<riemann_encabulator::gram::Gram2>(); }
    // API_TRAIT riemann_encabulator::gram::Gram2 [Copy]
    { fn check<T: core::marker::Copy>() {} check::<riemann_encabulator::gram::Gram2>(); }
    // API_TRAIT riemann_encabulator::gram::Gram2 [Debug]
    { fn check<T: core::fmt::Debug>() {} check::<riemann_encabulator::gram::Gram2>(); }
    // API_TRAIT riemann_encabulator::gram::Gram2 [Eq]
    { fn check<T: core::cmp::Eq>() {} check::<riemann_encabulator::gram::Gram2>(); }
    // API_TRAIT riemann_encabulator::gram::Gram2 [PartialEq]
    { fn check<T: core::cmp::PartialEq>() {} check::<riemann_encabulator::gram::Gram2>(); }
    // API_TRAIT riemann_encabulator::gram::RationalGram2 [Clone]
    { fn check<T: core::clone::Clone>() {} check::<riemann_encabulator::gram::RationalGram2>(); }
    // API_TRAIT riemann_encabulator::gram::RationalGram2 [Copy]
    { fn check<T: core::marker::Copy>() {} check::<riemann_encabulator::gram::RationalGram2>(); }
    // API_TRAIT riemann_encabulator::gram::RationalGram2 [Debug]
    { fn check<T: core::fmt::Debug>() {} check::<riemann_encabulator::gram::RationalGram2>(); }
    // API_TRAIT riemann_encabulator::gram::RationalGram2 [Eq]
    { fn check<T: core::cmp::Eq>() {} check::<riemann_encabulator::gram::RationalGram2>(); }
    // API_TRAIT riemann_encabulator::gram::RationalGram2 [PartialEq]
    { fn check<T: core::cmp::PartialEq>() {} check::<riemann_encabulator::gram::RationalGram2>(); }
    // API_TRAIT riemann_encabulator::interval::Interval [Clone]
    { fn check<T: core::clone::Clone>() {} check::<riemann_encabulator::interval::Interval>(); }
    // API_TRAIT riemann_encabulator::interval::Interval [Copy]
    { fn check<T: core::marker::Copy>() {} check::<riemann_encabulator::interval::Interval>(); }
    // API_TRAIT riemann_encabulator::interval::Interval [Debug]
    { fn check<T: core::fmt::Debug>() {} check::<riemann_encabulator::interval::Interval>(); }
    // API_TRAIT riemann_encabulator::interval::Interval [Eq]
    { fn check<T: core::cmp::Eq>() {} check::<riemann_encabulator::interval::Interval>(); }
    // API_TRAIT riemann_encabulator::interval::Interval [PartialEq]
    { fn check<T: core::cmp::PartialEq>() {} check::<riemann_encabulator::interval::Interval>(); }
    // API_TRAIT riemann_encabulator::matrix::Matrix [Clone]
    { fn check<T: core::clone::Clone>() {} check::<riemann_encabulator::matrix::Matrix<'static>>(); }
    // API_TRAIT riemann_encabulator::matrix::Matrix [Copy]
    { fn check<T: core::marker::Copy>() {} check::<riemann_encabulator::matrix::Matrix<'static>>(); }
    // API_TRAIT riemann_encabulator::matrix::Matrix [Debug]
    { fn check<T: core::fmt::Debug>() {} check::<riemann_encabulator::matrix::Matrix<'static>>(); }
    // API_TRAIT riemann_encabulator::matrix::RationalMatrix [Clone]
    { fn check<T: core::clone::Clone>() {} check::<riemann_encabulator::matrix::RationalMatrix<'static>>(); }
    // API_TRAIT riemann_encabulator::matrix::RationalMatrix [Copy]
    { fn check<T: core::marker::Copy>() {} check::<riemann_encabulator::matrix::RationalMatrix<'static>>(); }
    // API_TRAIT riemann_encabulator::matrix::RationalMatrix [Debug]
    { fn check<T: core::fmt::Debug>() {} check::<riemann_encabulator::matrix::RationalMatrix<'static>>(); }
    // API_TRAIT riemann_encabulator::rational::Rational [Clone]
    { fn check<T: core::clone::Clone>() {} check::<riemann_encabulator::rational::Rational>(); }
    // API_TRAIT riemann_encabulator::rational::Rational [Copy]
    { fn check<T: core::marker::Copy>() {} check::<riemann_encabulator::rational::Rational>(); }
    // API_TRAIT riemann_encabulator::rational::Rational [core::fmt::Display]
    { fn check<T: core::fmt::Display>() {} check::<riemann_encabulator::rational::Rational>(); }
    // API_TRAIT riemann_encabulator::rational::Rational [Debug]
    { fn check<T: core::fmt::Debug>() {} check::<riemann_encabulator::rational::Rational>(); }
    // API_TRAIT riemann_encabulator::rational::Rational [Eq]
    { fn check<T: core::cmp::Eq>() {} check::<riemann_encabulator::rational::Rational>(); }
    // API_TRAIT riemann_encabulator::rational::Rational [Hash]
    { fn check<T: core::hash::Hash>() {} check::<riemann_encabulator::rational::Rational>(); }
    // API_TRAIT riemann_encabulator::rational::Rational [Ord]
    { fn check<T: core::cmp::Ord>() {} check::<riemann_encabulator::rational::Rational>(); }
    // API_TRAIT riemann_encabulator::rational::Rational [PartialEq]
    { fn check<T: core::cmp::PartialEq>() {} check::<riemann_encabulator::rational::Rational>(); }
    // API_TRAIT riemann_encabulator::rational::Rational [PartialOrd]
    { fn check<T: core::cmp::PartialOrd>() {} check::<riemann_encabulator::rational::Rational>(); }
    // API_TRAIT riemann_encabulator::tree::Node [Clone]
    { fn check<T: core::clone::Clone>() {} check::<riemann_encabulator::tree::Node>(); }
    // API_TRAIT riemann_encabulator::tree::Node [Copy]
    { fn check<T: core::marker::Copy>() {} check::<riemann_encabulator::tree::Node>(); }
    // API_TRAIT riemann_encabulator::tree::Node [Debug]
    { fn check<T: core::fmt::Debug>() {} check::<riemann_encabulator::tree::Node>(); }
    // API_TRAIT riemann_encabulator::tree::Node [Eq]
    { fn check<T: core::cmp::Eq>() {} check::<riemann_encabulator::tree::Node>(); }
    // API_TRAIT riemann_encabulator::tree::Node [PartialEq]
    { fn check<T: core::cmp::PartialEq>() {} check::<riemann_encabulator::tree::Node>(); }
}

#[test]
fn exported_fields_and_variants() {
    let Gram2 { aa, ab, bb } = Gram2 { aa: 1, ab: 2, bb: 3 };
    let _: (i128, i128, i128) = (aa, ab, bb);
    let RationalGram2 { aa, ab, bb } = RationalGram2 { aa: Rational::ONE, ab: Rational::ZERO, bb: Rational::ONE };
    let _: (Rational, Rational, Rational) = (aa, ab, bb);
    let node = Node::Fork { cost: Rational::ZERO, left: 1, right: 2 };
    match node { Node::Fork { cost, left, right } => { let _: (Rational, usize, usize) = (cost, left, right); }, Node::Leaf(cost) => { let _: Rational = cost; } }
    let _ = match Error::Overflow { Error::Overflow => 0, Error::InvalidDomain => 1, Error::DimensionMismatch => 2 };
    let _ = match Verdict::Certified { Verdict::Certified => 0, Verdict::Refuted => 1, Verdict::Inconclusive => 2 };
}

#[test]
fn non_static_borrows() {
    let a = [1_i64];
    let m = Matrix::new(1, 1, &a).unwrap();
    assert_eq!(m.row(0), Some(&a[..]));
    let a = [Rational::ONE];
    let b = [Rational::ONE];
    let mut out = [Rational::ZERO];
    let m = RationalMatrix::new(1, 1, &a).unwrap();
    m.mul_into(RationalMatrix::new(1, 1, &b).unwrap(), &mut out).unwrap();
    assert_eq!(out, a);
}
