use task::round_even;

#[test]
fn positive_ties_round_to_even() {
    assert_eq!(round_even(0.5), 0.0);
    assert_eq!(round_even(1.5), 2.0);
    assert_eq!(round_even(2.5), 2.0);
    assert_eq!(round_even(3.5), 4.0);
    assert_eq!(round_even(4.5), 4.0);
    assert_eq!(round_even(5.5), 6.0);
}

#[test]
fn negative_ties_round_to_even() {
    assert_eq!(round_even(-0.5), 0.0);
    assert!(round_even(-0.5).is_sign_negative());
    assert_eq!(round_even(-1.5), -2.0);
    assert_eq!(round_even(-2.5), -2.0);
    assert_eq!(round_even(-3.5), -4.0);
}

#[test]
fn non_ties_round_to_nearest() {
    assert_eq!(round_even(2.4), 2.0);
    assert_eq!(round_even(2.6), 3.0);
    assert_eq!(round_even(-2.4), -2.0);
    assert_eq!(round_even(-2.6), -3.0);
}

#[test]
fn special_values() {
    assert!(round_even(f64::NAN).is_nan());
    assert_eq!(round_even(f64::INFINITY), f64::INFINITY);
    assert_eq!(round_even(f64::NEG_INFINITY), f64::NEG_INFINITY);
    assert!(round_even(-0.0).is_sign_negative());
    assert_eq!(round_even(0.0), 0.0);
}

#[test]
fn large_values() {
    assert_eq!(round_even(1e300), 1e300);
    assert_eq!(round_even(1e300 + 0.5), 1e300);
    assert_eq!(round_even(-1e300), -1e300);
}

#[test]
fn integers_are_unchanged() {
    for value in [-1000.0, -1.0, 0.0, 1.0, 1000.0] {
        assert_eq!(round_even(value), value);
    }
}
