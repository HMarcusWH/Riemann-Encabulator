use riemann_encabulator::{
    certificate::{verify_positive_factor, Verdict},
    matrix::Matrix,
    Error,
};

fn main() -> Result<(), Error> {
    let a = Matrix::new(2, 2, &[5, 2, 2, 5])?;
    let r = Matrix::new(2, 2, &[1, 1, 1, 1])?;
    let verdict = verify_positive_factor(a, r, 3)?;
    assert_eq!(verdict, Verdict::Certified);
    println!("{verdict:?}");
    Ok(())
}
