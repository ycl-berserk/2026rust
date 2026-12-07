use task::Interval;

#[test]
fn tuple_try_from() {
    assert_eq!(
        Interval::try_from((1, 3)),
        Ok(Interval { start: 1, end: 3 })
    );
    assert_eq!(
        Interval::try_from((1, 1)),
        Ok(Interval { start: 1, end: 1 })
    );
    assert!(Interval::try_from((3, 1)).is_err());
}

#[test]
fn array_try_from() {
    assert_eq!(
        Interval::try_from([2, 5]),
        Ok(Interval { start: 2, end: 5 })
    );
    assert_eq!(
        Interval::try_from([2, 2]),
        Ok(Interval { start: 2, end: 2 })
    );
    assert!(Interval::try_from([5, 2]).is_err());
}
