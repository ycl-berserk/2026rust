use std::panic::{catch_unwind, AssertUnwindSafe};
use task::{median, StatsError};

#[test]
fn empty_slice_is_empty_error() {
    assert_eq!(median(&mut []), Err(StatsError::Empty));
}

#[test]
fn nan_is_reported_not_panicked() {
    let mut single = [f64::NAN];
    assert_eq!(median(&mut single), Err(StatsError::NotANumber));

    let mut mixed = [1.0, 2.0, f64::NAN, 4.0];
    assert_eq!(median(&mut mixed), Err(StatsError::NotANumber));

    let mut infinite = [f64::INFINITY, f64::NAN];
    assert_eq!(median(&mut infinite), Err(StatsError::NotANumber));
}

#[test]
fn odd_length_returns_middle() {
    assert_eq!(median(&mut [3.0, 1.0, 2.0]), Ok(2.0));
    assert_eq!(median(&mut [5.0]), Ok(5.0));
    assert_eq!(median(&mut [-1.0, -5.0, -3.0]), Ok(-3.0));
    assert_eq!(median(&mut [1.0, 1.0, 1.0]), Ok(1.0));
}

#[test]
fn even_length_averages_middle_two() {
    assert_eq!(median(&mut [4.0, 1.0, 3.0, 2.0]), Ok(2.5));
    assert_eq!(median(&mut [1.0, 2.0]), Ok(1.5));
    assert_eq!(median(&mut [-4.0, -1.0, -3.0, -2.0]), Ok(-2.5));
    assert_eq!(median(&mut [10.0, 2.0, 8.0, 4.0]), Ok(6.0));
}

#[test]
fn sorts_in_place_ascending() {
    let mut values = [5.0, 1.0, 4.0, 2.0, 3.0];
    let _ = median(&mut values);
    assert_eq!(values, [1.0, 2.0, 3.0, 4.0, 5.0]);
}

#[test]
fn infinities_are_valid_values() {
    assert_eq!(median(&mut [f64::INFINITY]), Ok(f64::INFINITY));
    assert_eq!(median(&mut [f64::NEG_INFINITY, 0.0]), Ok(f64::NEG_INFINITY));
    assert_eq!(
        median(&mut [1.0, f64::INFINITY]),
        Ok(f64::INFINITY)
    );
}

#[test]
fn never_panics() {
    let mut cases: Vec<Vec<f64>> = vec![
        vec![],
        vec![f64::NAN],
        vec![f64::NAN, f64::NAN],
        vec![f64::INFINITY, f64::NEG_INFINITY],
        vec![0.0, -0.0],
        vec![f64::MIN, f64::MAX],
    ];
    for case in &mut cases {
        let result = catch_unwind(AssertUnwindSafe(|| median(case)));
        assert!(result.is_ok(), "输入 {:?} 时 panic 了", case);
    }
}
