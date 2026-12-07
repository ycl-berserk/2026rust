use task::Percentage;

#[test]
fn numeric_percentages() {
    assert_eq!(Percentage::try_from(0), Ok(Percentage(0)));
    assert_eq!(Percentage::try_from(100), Ok(Percentage(100)));
    assert_eq!(Percentage::try_from(42), Ok(Percentage(42)));
    assert!(Percentage::try_from(-1).is_err());
    assert!(Percentage::try_from(101).is_err());
    assert!(Percentage::try_from(i32::MIN).is_err());
    assert!(Percentage::try_from(i32::MAX).is_err());
}

#[test]
fn string_percentages() {
    assert_eq!(Percentage::try_from("0"), Ok(Percentage(0)));
    assert_eq!(Percentage::try_from("100"), Ok(Percentage(100)));
    assert!(Percentage::try_from("101").is_err());
    assert!(Percentage::try_from("-1").is_err());
    assert!(Percentage::try_from("abc").is_err());
    assert!(Percentage::try_from("").is_err());
}
