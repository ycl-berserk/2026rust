use std::collections::VecDeque;
use task::retain_back;

#[test]
fn keeps_tail() {
    let mut d: VecDeque<i32> = (0..5).collect();
    retain_back(&mut d, 2);
    assert_eq!(d, vec![3, 4]);
}

#[test]
fn zero_clears() {
    let mut d: VecDeque<i32> = (0..3).collect();
    retain_back(&mut d, 0);
    assert!(d.is_empty());
}

#[test]
fn large_is_noop() {
    let mut d: VecDeque<i32> = vec![7, 8, 9].into();
    retain_back(&mut d, 99);
    assert_eq!(d, vec![7, 8, 9]);
}

#[test]
fn empty_is_noop() {
    let mut d: VecDeque<i32> = VecDeque::new();
    retain_back(&mut d, 3);
    assert!(d.is_empty());
}
