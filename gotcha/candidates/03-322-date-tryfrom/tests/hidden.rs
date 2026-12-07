use task::Date;

#[test]
fn valid_dates() {
    assert_eq!(
        Date::try_from((2024, 2, 29)),
        Ok(Date { year: 2024, month: 2, day: 29 })
    );
    assert_eq!(
        Date::try_from((2023, 2, 28)),
        Ok(Date { year: 2023, month: 2, day: 28 })
    );
    assert_eq!(
        Date::try_from((2024, 12, 31)),
        Ok(Date { year: 2024, month: 12, day: 31 })
    );
}

#[test]
fn invalid_dates() {
    assert!(Date::try_from((2023, 2, 29)).is_err());
    assert!(Date::try_from((2024, 4, 31)).is_err());
    assert!(Date::try_from((2024, 0, 1)).is_err());
    assert!(Date::try_from((2024, 13, 1)).is_err());
    assert!(Date::try_from((2024, 1, 0)).is_err());
    assert!(Date::try_from((0, 1, 1)).is_err());
    assert!(Date::try_from((10000, 1, 1)).is_err());
}

#[test]
fn array_form() {
    assert_eq!(
        Date::try_from([2024, 2, 29]),
        Ok(Date { year: 2024, month: 2, day: 29 })
    );
    assert!(Date::try_from([2023, 2, 29]).is_err());
}
