use std::panic::{catch_unwind, AssertUnwindSafe};
use task::average;

#[test]
fn empty_slice_returns_none() {
    assert_eq!(average(&[]), None);
}

#[test]
fn single_element() {
    assert_eq!(average(&[0]), Some(0));
    assert_eq!(average(&[-7]), Some(-7));
    assert_eq!(average(&[i32::MAX]), Some(i32::MAX));
    assert_eq!(average(&[i32::MIN]), Some(i32::MIN));
}

#[test]
fn divides_and_truncates_toward_zero() {
    assert_eq!(average(&[1, 2]), Some(1));
    assert_eq!(average(&[-1, -2]), Some(-1));
    assert_eq!(average(&[7, 8]), Some(7));
    assert_eq!(average(&[-7, -8]), Some(-7));
    assert_eq!(average(&[5, 5]), Some(5));
}

#[test]
fn all_max_values_do_not_overflow() {
    assert_eq!(average(&[i32::MAX, i32::MAX]), Some(i32::MAX));
    assert_eq!(average(&[i32::MAX; 3]), Some(i32::MAX));
    assert_eq!(average(&[i32::MAX; 9]), Some(i32::MAX));
}

#[test]
fn all_min_values_do_not_overflow() {
    assert_eq!(average(&[i32::MIN, i32::MIN]), Some(i32::MIN));
    assert_eq!(average(&[i32::MIN; 3]), Some(i32::MIN));
    assert_eq!(average(&[i32::MIN; 9]), Some(i32::MIN));
}

#[test]
fn mixed_extremes_do_not_overflow() {
    // (i32::MIN + i32::MAX) == -1，除以 2 向零截断为 0。
    assert_eq!(average(&[i32::MIN, i32::MAX]), Some(0));
    assert_eq!(average(&[i32::MAX, i32::MAX, i32::MIN]), Some((i32::MAX / 3) as i32));
}

#[test]
fn never_panics_on_edge_inputs() {
    let cases: Vec<Vec<i32>> = vec![
        vec![],
        vec![0],
        vec![-1, -2],
        vec![i32::MAX, i32::MAX],
        vec![i32::MIN, i32::MIN],
        vec![i32::MAX, i32::MAX, i32::MIN, i32::MIN],
        vec![i32::MAX; 1000],
        vec![i32::MIN; 1000],
    ];
    for case in cases {
        let result = catch_unwind(AssertUnwindSafe(|| average(&case)));
        assert!(result.is_ok(), "输入 {:?} 时 panic 了", case);
    }
}
