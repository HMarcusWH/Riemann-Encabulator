use riemann_encabulator::{polynomial, rational::Rational, Error};

fn main() -> Result<(), Error> {
    let nodes = [-1, 0, 2].map(Rational::from_integer);
    let samples = [6, 1, 9].map(Rational::from_integer);
    let mut coefficients = [Rational::ZERO; 3];
    let mut scratch = [Rational::ZERO; 3];
    polynomial::interpolate_into(&nodes, &samples, &mut coefficients, &mut scratch)?;
    assert_eq!(coefficients, [1, -2, 3].map(Rational::from_integer));
    for (&node, &sample) in nodes.iter().zip(&samples) {
        assert_eq!(polynomial::evaluate(&coefficients, node)?, sample);
    }
    println!("Ascending coefficients: {coefficients:?}");
    Ok(())
}
