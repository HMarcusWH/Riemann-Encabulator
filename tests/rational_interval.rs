use riemann_encabulator::{interval::Interval, rational::Rational, Error};

fn q(n: i64, d: i64) -> Rational {
    Rational::new(n, d).unwrap()
}

#[test]
fn rational_reference_fixtures() {
    let mut count = 0;
    for line in include_str!("fixtures/rational.tsv").lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let v: Vec<i64> = line
            .split_whitespace()
            .map(|field| field.parse().expect("integer fixture"))
            .collect();
        assert_eq!(v.len(), 12);
        let a = q(v[0], v[1]);
        let b = q(v[2], v[3]);
        for (result, index) in [
            (a.checked_add(b), 4),
            (a.checked_sub(b), 6),
            (a.checked_mul(b), 8),
            (a.checked_div(b), 10),
        ] {
            let result = result.unwrap();
            assert_eq!(result.numerator(), v[index]);
            assert_eq!(result.denominator(), v[index + 1]);
        }
        count += 1;
    }
    assert_eq!(count, 6);
}

#[test]
fn canonical_representation_and_order() {
    assert_eq!(q(0, i64::MAX), Rational::ZERO);
    assert_eq!(q(-6, 8), q(-3, 4));
    assert_eq!(q(i64::MIN, 2), q(i64::MIN / 2, 1));
    assert!(q(-1, 3) > q(-1, 2));
    assert!(q(i64::MAX - 1, i64::MAX) < Rational::ONE);
    assert_eq!(q(1, 2).checked_div(q(-3, 4)), Ok(q(-2, 3)));
    assert_eq!(
        q(i64::MIN, 1).checked_sub(q(i64::MIN, 1)),
        Ok(Rational::ZERO)
    );
    assert_eq!(
        q(i64::MIN, 1).checked_div(q(i64::MIN, 1)),
        Ok(Rational::ONE)
    );
}

#[test]
fn representation_errors() {
    assert_eq!(Rational::new(1, 0), Err(Error::InvalidDomain));
    assert_eq!(Rational::new(1, -1), Err(Error::InvalidDomain));
    assert_eq!(
        Rational::ONE.checked_div(Rational::ZERO),
        Err(Error::InvalidDomain)
    );
    assert_eq!(
        q(i64::MAX, 1).checked_add(Rational::ONE),
        Err(Error::Overflow)
    );
    assert_eq!(
        q(i64::MIN, 1).checked_sub(Rational::ONE),
        Err(Error::Overflow)
    );
    assert_eq!(q(i64::MIN, 1).checked_neg(), Err(Error::Overflow));
    assert_eq!(q(i64::MIN, 1).checked_div(q(-1, 1)), Err(Error::Overflow));
    assert_eq!(
        q(1, i64::MAX).checked_mul(q(1, i64::MAX)),
        Err(Error::Overflow)
    );
}

#[test]
fn rational_small_domain_identities() {
    for n in -5..=5 {
        for d in 1..=5 {
            let a = q(n, d);
            for m in -5..=5 {
                for e in 1..=5 {
                    let b = q(m, e);
                    let sum = a.checked_add(b).unwrap();
                    assert_eq!(sum, b.checked_add(a).unwrap());
                    assert_eq!(sum.checked_sub(b), Ok(a));
                    assert_eq!(a.checked_mul(b), b.checked_mul(a));
                    assert_eq!(
                        a.cmp(&b),
                        (i128::from(n) * i128::from(e)).cmp(&(i128::from(m) * i128::from(d)))
                    );
                    if b != Rational::ZERO {
                        assert_eq!(a.checked_mul(b).unwrap().checked_div(b), Ok(a));
                    }
                }
            }
        }
    }
}

#[test]
fn closed_interval_examples() {
    let a = Interval::new(q(-1, 2), q(2, 3)).unwrap();
    let b = Interval::new(q(1, 4), q(3, 2)).unwrap();
    assert_eq!(a.checked_add(b), Interval::new(q(-1, 4), q(13, 6)));
    assert_eq!(a.checked_sub(b), Interval::new(q(-2, 1), q(5, 12)));
    assert_eq!(a.checked_mul(b), Interval::new(q(-3, 4), q(1, 1)));
    assert_eq!(a.checked_div(b), Interval::new(q(-2, 1), q(8, 3)));
    let negative = Interval::new(q(-4, 1), q(-2, 1)).unwrap();
    assert_eq!(
        Interval::point(Rational::ONE).checked_div(negative),
        Interval::new(q(-1, 2), q(-1, 4))
    );
}

#[test]
fn interval_rejections() {
    assert_eq!(
        Interval::new(Rational::ONE, Rational::ZERO),
        Err(Error::InvalidDomain)
    );
    let a = Interval::point(Rational::ONE);
    for b in [
        Interval::point(Rational::ZERO),
        Interval::new(q(-1, 1), Rational::ZERO).unwrap(),
        Interval::new(Rational::ZERO, Rational::ONE).unwrap(),
        Interval::new(q(-1, 1), Rational::ONE).unwrap(),
    ] {
        assert_eq!(a.checked_div(b), Err(Error::InvalidDomain));
    }
    assert_eq!(
        Interval::point(q(i64::MAX, 1)).checked_add(a),
        Err(Error::Overflow)
    );
}

#[test]
fn finite_interval_containment_grid() {
    // Sample small real-rational pairs independently of their endpoint values.
    for lo in -3..=3 {
        for hi in lo..=3 {
            let a = Interval::new(q(lo, 1), q(hi, 1)).unwrap();
            for l in -3..=3 {
                for h in l..=3 {
                    let b = Interval::new(q(l, 1), q(h, 1)).unwrap();
                    let add = a.checked_add(b).unwrap();
                    let sub = a.checked_sub(b).unwrap();
                    let mul = a.checked_mul(b).unwrap();
                    let div = if b.contains(Rational::ZERO) {
                        None
                    } else {
                        Some(a.checked_div(b).unwrap())
                    };
                    for x in [a.lower(), q(lo + hi, 2), a.upper()] {
                        for y in [b.lower(), q(l + h, 2), b.upper()] {
                            assert!(add.contains(x.checked_add(y).unwrap()));
                            assert!(sub.contains(x.checked_sub(y).unwrap()));
                            assert!(mul.contains(x.checked_mul(y).unwrap()));
                            if let Some(div) = div {
                                assert!(div.contains(x.checked_div(y).unwrap()));
                            }
                        }
                    }
                }
            }
        }
    }
}
