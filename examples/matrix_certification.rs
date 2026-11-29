use riemann_encabulator::{certificate::verify_positive_factor, matrix::Matrix, Error};

fn main() -> Result<(), Error> {
    let a = Matrix::new(2, 2, &[5, 2, 2, 5])?;
    let r = Matrix::new(2, 2, &[1, 1, 1, 1])?;
    println!("{:?}", verify_positive_factor(a, r, 3)?);
    Ok(())
}
