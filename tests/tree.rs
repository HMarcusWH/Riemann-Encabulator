//! Shared exact finite-tree cases and bounded-resource controls.
use riemann_encabulator::{
    rational::Rational,
    tree::{self, Node},
    Error,
};
use std::collections::BTreeSet;

fn q(raw: &str) -> Rational {
    let (n, d) = raw.split_once('/').unwrap_or((raw, "1"));
    Rational::new(n.parse().unwrap(), d.parse().unwrap()).unwrap()
}

fn node(raw: &str) -> Node {
    let fields: Vec<_> = raw.split(':').collect();
    match fields.as_slice() {
        ["L", cost] => Node::Leaf(q(cost)),
        ["F", cost, left, right] => Node::Fork {
            cost: q(cost),
            left: left.parse().unwrap(),
            right: right.parse().unwrap(),
        },
        _ => panic!("invalid node fixture"),
    }
}

fn nodes(raw: &str) -> Vec<Node> {
    if raw == "-" {
        Vec::new()
    } else {
        raw.split(',').map(node).collect()
    }
}

fn node_text(n: Node) -> String {
    match n {
        Node::Leaf(cost) => format!("L:{cost}"),
        Node::Fork { cost, left, right } => format!("F:{cost}:{left}:{right}"),
    }
}

fn result_text<T: core::fmt::Display>(result: Result<T, Error>) -> String {
    match result {
        Ok(v) => v.to_string(),
        Err(e) => format!("{e:?}"),
    }
}

fn case(op: &str, args: &[&str]) -> String {
    if op == "node" {
        return node_text(node(args[0]));
    }
    let n = nodes(args[0]);
    let mut depths = vec![usize::MAX; n.len()];
    let mut values = vec![Rational::ZERO; n.len()];
    if op == "validate" {
        return match tree::validate(&n, &mut depths) {
            Ok(()) => depths
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(","),
            Err(e) => format!("{e:?}"),
        };
    }
    let delay = args[1].parse().unwrap();
    match op {
        "value" => result_text(tree::value(&n, delay, &mut depths, &mut values)),
        "cover" => result_text(tree::can_cover(
            &n,
            q(args[2]),
            delay,
            &mut depths,
            &mut values,
        )),
        "high" => result_text(tree::has_high_path(
            &n,
            q(args[2]),
            delay,
            &mut depths,
            &mut values,
        )),
        _ => panic!("unknown tree fixture operation {op}"),
    }
}

#[test]
fn shared_tree_cases() {
    let mut ids = BTreeSet::new();
    for line in include_str!("fixtures/tree.tsv").lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 4);
        let id = fields[0];
        assert!(ids.insert(id), "duplicate case {id}");
        let args: Vec<_> = fields[2].split(';').collect();
        assert_eq!(case(fields[1], &args), fields[3], "case {id}");
        println!("RUST_REFERENCE_CASE {id}: PASS");
    }
    assert_eq!(ids.len(), 50);
}

#[test]
fn node_controls() {
    let a = Node::Leaf(q("2/4"));
    let b = a;
    assert_eq!(a, b);
    assert_eq!(a, Node::Leaf(q("1/2")));
    assert_ne!(a, node("F:1/2:1:2"));
    assert_ne!(node("F:1:1:2"), node("F:1:2:1"));
    assert!(format!("{a:?}").starts_with("Leaf"));
}

#[test]
fn topology_controls() {
    let valid = nodes("F:2:1:2,L:1,L:3");
    let mut wrong = [77; 2];
    assert_eq!(
        tree::validate(&valid, &mut wrong),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(wrong, [77; 2]);
    assert_eq!(tree::validate(&[], &mut []), Err(Error::InvalidDomain));
    for raw in [
        "F:1:1:1,L:0",
        "F:1:0:1,L:0",
        "F:1:1:3,L:0,L:0",
        "F:1:1:2,L:0,L:0,L:0",
        "F:1:1:2,F:1:3:4,F:1:4:5,L:0,L:0,L:0",
        "F:1:2:3,L:0,L:0,L:0",
    ] {
        let n = nodes(raw);
        let mut depths = vec![0; n.len()];
        assert_eq!(tree::validate(&n, &mut depths), Err(Error::InvalidDomain));
    }
    let bad = [
        Node::Fork {
            cost: Rational::ZERO,
            left: 1,
            right: usize::MAX,
        },
        Node::Leaf(Rational::ZERO),
    ];
    assert_eq!(tree::validate(&bad, &mut [0; 2]), Err(Error::InvalidDomain));
}

#[test]
fn value_workspace_and_deep_controls() {
    let n = nodes("F:2:1:2,L:1,L:3");
    let mut d = [77; 3];
    let mut v = [q("7"); 2];
    assert_eq!(
        tree::value(&n, 0, &mut d, &mut v),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(d, [77; 3]);
    assert_eq!(v, [q("7"); 2]);
    let mut v = [q("7"); 3];
    let mut d = [77; 2];
    assert_eq!(
        tree::value(&n, 0, &mut d, &mut v),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(d, [77; 2]);
    assert_eq!(v, [q("7"); 3]);
    let invalid = nodes("F:2:1:1,L:1,L:3");
    assert_eq!(
        tree::value(&invalid, 0, &mut [0; 3], &mut v),
        Err(Error::InvalidDomain)
    );
    assert_eq!(v, [q("7"); 3]);
    let depth = 20_000;
    let mut deep = Vec::with_capacity(2 * depth + 1);
    for i in 0..depth {
        deep.push(Node::Fork {
            cost: Rational::ZERO,
            left: i + 1,
            right: depth + 1 + i,
        });
    }
    deep.resize(2 * depth + 1, Node::Leaf(Rational::ONE));
    let mut depths = vec![0; deep.len()];
    let mut values = vec![Rational::ZERO; deep.len()];
    assert_eq!(
        tree::value(&deep, 0, &mut depths, &mut values),
        Ok(Rational::ZERO)
    );
    assert_eq!(
        tree::value(&deep, usize::MAX, &mut depths, &mut values),
        Ok(Rational::ONE)
    );
    assert_eq!(depths[depth], depth);
}

#[test]
fn cover_controls() {
    let n = nodes("F:-1/2:1:2,L:-1,L:1/3");
    let mut d = [0; 3];
    let mut v = [Rational::ZERO; 3];
    assert_eq!(tree::can_cover(&n, q("-1/2"), 0, &mut d, &mut v), Ok(true));
    assert_eq!(tree::can_cover(&n, q("-1/2"), 1, &mut d, &mut v), Ok(false));
    assert_eq!(
        tree::can_cover(&n, Rational::ZERO, 0, &mut [], &mut v),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        tree::can_cover(&[], Rational::ZERO, 0, &mut [], &mut []),
        Err(Error::InvalidDomain)
    );
}

#[test]
fn high_path_controls() {
    let n = nodes("F:-1/2:1:2,L:-1,L:1/3");
    let mut d = [0; 3];
    let mut v = [Rational::ZERO; 3];
    assert_eq!(
        tree::has_high_path(&n, q("-1/2"), 0, &mut d, &mut v),
        Ok(false)
    );
    assert_eq!(
        tree::has_high_path(&n, q("-1/2"), 1, &mut d, &mut v),
        Ok(true)
    );
    assert_eq!(
        tree::has_high_path(&n, Rational::ZERO, 0, &mut d, &mut []),
        Err(Error::DimensionMismatch)
    );
    assert_eq!(
        tree::has_high_path(&[], Rational::ZERO, 0, &mut [], &mut []),
        Err(Error::InvalidDomain)
    );
    let extrema = [Node::Leaf(Rational::from_integer(i64::MIN))];
    assert_eq!(
        tree::has_high_path(
            &extrema,
            Rational::from_integer(i64::MIN),
            usize::MAX,
            &mut [0],
            &mut [Rational::ZERO]
        ),
        Ok(false)
    );
}
