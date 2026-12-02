use task::drain_evens;

#[test]
fn drains_all_evens_and_keeps_odds() {
    let mut values = vec![1, 2, 3, 4, 5, 6];
    let collected: Vec<i32> = drain_evens(&mut values).collect();
    assert_eq!(collected, vec![2, 4, 6]);
    assert_eq!(values, vec![1, 3, 5]);
}

#[test]
fn empty_and_no_matches() {
    let mut empty: Vec<i32> = Vec::new();
    assert_eq!(drain_evens(&mut empty).count(), 0);
    assert_eq!(empty, Vec::<i32>::new());

    let mut odds = vec![1, 3, 5, 7];
    assert_eq!(drain_evens(&mut odds).count(), 0);
    assert_eq!(odds, vec![1, 3, 5, 7]);
}

#[test]
fn all_evens() {
    let mut values = vec![2, 4, 6, 8];
    let collected: Vec<i32> = drain_evens(&mut values).collect();
    assert_eq!(collected, vec![2, 4, 6, 8]);
    assert!(values.is_empty());
}

#[test]
fn dropping_early_keeps_unvisited_evens() {
    let mut values = vec![1, 2, 3, 4, 5, 6];
    {
        let mut iter = drain_evens(&mut values);
        assert_eq!(iter.next(), Some(2));
        // 提前 drop，4 和 6 不应该被删除。
    }
    assert!(values.contains(&1));
    assert!(values.contains(&3));
    assert!(values.contains(&4));
    assert!(values.contains(&5));
    assert!(values.contains(&6));
    assert!(!values.contains(&2));
}

#[test]
fn partial_drain_then_collect_rest() {
    let mut values = vec![2, 4, 6, 8, 10];
    {
        let mut iter = drain_evens(&mut values);
        assert_eq!(iter.next(), Some(2));
        assert_eq!(iter.next(), Some(4));
    }
    assert!(values.contains(&6));
    assert!(values.contains(&8));
    assert!(values.contains(&10));
    assert_eq!(values.len(), 3);
}

#[test]
fn negative_numbers_are_also_checked() {
    let mut values = vec![-4, -3, -2, -1, 0, 1, 2];
    let collected: Vec<i32> = drain_evens(&mut values).collect();
    assert_eq!(collected, vec![-4, -2, 0, 2]);
    assert_eq!(values, vec![-3, -1, 1]);
}
