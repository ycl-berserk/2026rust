use task::drain_range_evens;

#[test]
fn full_range() {
    let mut values = vec![1, 2, 3, 4, 5, 6];
    let removed: Vec<i32> = drain_range_evens(&mut values, 0, 6).collect();
    assert_eq!(removed, vec![2, 4, 6]);
    assert_eq!(values, vec![1, 3, 5]);
}

#[test]
fn sub_range_leaves_outside_untouched() {
    let mut values = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let removed: Vec<i32> = drain_range_evens(&mut values, 2, 6).collect();
    assert_eq!(removed, vec![4, 6]);
    assert_eq!(values, vec![1, 2, 3, 5, 7, 8]);
}

#[test]
fn start_after_end_is_empty_and_no_panic() {
    let mut values = vec![2, 4, 6, 8];
    assert_eq!(drain_range_evens(&mut values, 3, 1).count(), 0);
    assert_eq!(values, vec![2, 4, 6, 8]);

    assert_eq!(drain_range_evens(&mut values, 2, 2).count(), 0);
    assert_eq!(values, vec![2, 4, 6, 8]);
}

#[test]
fn out_of_bounds_is_clamped() {
    let mut values = vec![1, 2, 3, 4];
    let removed: Vec<i32> = drain_range_evens(&mut values, 1, usize::MAX).collect();
    assert_eq!(removed, vec![2, 4]);
    assert_eq!(values, vec![1, 3]);
}

#[test]
fn drop_early_keeps_unvisited_inside_range() {
    let mut values = vec![0, 2, 4, 6, 8];
    {
        let mut iter = drain_range_evens(&mut values, 1, 4);
        assert_eq!(iter.next(), Some(2));
    }
    // 区间内的 4、6 不能被删；区间外的 0、8 也不能动。
    assert!(values.contains(&0));
    assert!(values.contains(&4));
    assert!(values.contains(&6));
    assert!(values.contains(&8));
    assert!(!values.contains(&2));
}

#[test]
fn no_evens_in_range() {
    let mut values = vec![1, 2, 3, 4, 5];
    assert_eq!(drain_range_evens(&mut values, 0, 1).count(), 0);
    assert_eq!(values, vec![1, 2, 3, 4, 5]);
}
