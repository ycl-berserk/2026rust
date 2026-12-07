use task::Fraction;

#[test]
fn tuple_fractions() {
    assert_eq!(
        Fraction::try_from((1, 2)),
        Ok(Fraction { numerator: 1, denominator: 2 })
    );
    assert_eq!(
        Fraction::try_from((-3, 4)),
        Ok(Fraction { numerator: -3, denominator: 4 })
    );
    assert!(Fraction::try_from((1, 0)).is_err());
    assert!(Fraction::try_from((0, 0)).is_err());
}

#[test]
fn array_fractions() {
    assert_eq!(
        Fraction::try_from([5, 6]),
        Ok(Fraction { numerator: 5, denominator: 6 })
    );
    assert!(Fraction::try_from([5, 0]).is_err());
}
