use task::next_after;

#[test]
fn next_up_from_one() {
    assert_eq!(next_after(1.0, true).to_bits(), 1.0f64.next_up().to_bits());
    assert_eq!(next_after(1.0, true), 1.0000000000000002);
}

#[test]
fn next_down_from_one() {
    assert_eq!(next_after(1.0, false), 0.9999999999999999);
    assert_eq!(next_after(1.5, false), 1.4999999999999998);
}

#[test]
fn zero_and_negative_zero() {
    // 0.0 往下是负的最小次正规数。
    assert_eq!(
        next_after(0.0, false).to_bits(),
        f64::from_bits(0x8000_0000_0000_0001).to_bits()
    );
    // -0.0 往上是正的最小次正规数。
    assert_eq!(
        next_after(-0.0, true).to_bits(),
        f64::from_bits(0x0000_0000_0000_0001).to_bits()
    );
}

#[test]
fn infinity_and_max() {
    assert_eq!(next_after(f64::MAX, true), f64::INFINITY);
    assert_eq!(next_after(f64::INFINITY, true), f64::INFINITY);
    assert_eq!(next_after(f64::NEG_INFINITY, false), f64::NEG_INFINITY);
    assert_eq!(next_after(f64::MIN, false), f64::NEG_INFINITY);
}

#[test]
fn nan_stays_nan() {
    assert!(next_after(f64::NAN, true).is_nan());
    assert!(next_after(f64::NAN, false).is_nan());
}

#[test]
fn one_step_is_irreversible_for_normal_values() {
    for value in [1.0, -1.0, 0.1, 123.456, f64::MIN_POSITIVE] {
        let up = next_after(value, true);
        assert_eq!(next_after(up, false), value, "value={value}");
        let down = next_after(value, false);
        assert_eq!(next_after(down, true), value, "value={value}");
    }
}
