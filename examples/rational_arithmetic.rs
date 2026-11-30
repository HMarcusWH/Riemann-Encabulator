use riemann_encabulator::{rational::Rational, Error};

fn main() -> Result<(), Error> {
    let a = Rational::new(2, 4)?;
    let b = Rational::new(1, 3)?;
    let sum = a.checked_add(b)?;
    assert_eq!(sum, Rational::new(5, 6)?);
    assert_eq!(a.checked_div(Rational::ZERO), Err(Error::InvalidDomain));
    println!("{a} + {b} = {sum}");
    Ok(())
}
