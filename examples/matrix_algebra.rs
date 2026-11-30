use riemann_encabulator::{matrix::RationalMatrix, rational::Rational, Error};

fn main() -> Result<(), Error> {
    let a = [1, 2, 3, 4].map(Rational::from_integer);
    let b = [2, 0, 1, 3].map(Rational::from_integer);
    let a = RationalMatrix::new(2, 2, &a)?;
    let b = RationalMatrix::new(2, 2, &b)?;
    let mut output = [Rational::ZERO; 4];
    a.mul_into(b, &mut output)?;
    assert_eq!(output, [4, 6, 10, 12].map(Rational::from_integer));
    assert_eq!(a.transpose().get(0, 1), Some(Rational::from_integer(3)));
    println!("Product: {output:?}");
    Ok(())
}
