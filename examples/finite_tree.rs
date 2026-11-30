use riemann_encabulator::{
    rational::Rational,
    tree::{self, Node},
    Error,
};

fn main() -> Result<(), Error> {
    let nodes = [
        Node::Fork {
            cost: Rational::from_integer(2),
            left: 1,
            right: 2,
        },
        Node::Leaf(Rational::ONE),
        Node::Leaf(Rational::from_integer(3)),
    ];
    let mut depths = [0; 3];
    let mut values = [Rational::ZERO; 3];
    let value = tree::value(&nodes, 0, &mut depths, &mut values)?;
    assert_eq!(value, Rational::from_integer(2));
    println!("Finite scalar tree value: {value}");
    Ok(())
}
