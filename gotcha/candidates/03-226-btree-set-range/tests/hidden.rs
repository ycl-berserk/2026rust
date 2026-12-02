use std::collections::BTreeSet;
use task::drain_range;

fn set_from(values: &[i32]) -> BTreeSet<i32> {
    values.iter().copied().collect()
}

#[test]
fn sub_range_only() {
    let mut set = set_from(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    let removed: Vec<i32> = drain_range(&mut set, 3, 8).collect();
    assert_eq!(removed, vec![4, 6]);
    assert_eq!(
        set.iter().copied().collect::<Vec<_>>(),
        vec![0, 1, 2, 3, 5, 7, 8, 9]
    );
}

#[test]
fn reversed_range_is_empty() {
    let mut set = set_from(&[1, 2, 3, 4, 5]);
    assert_eq!(drain_range(&mut set, 5, 2).count(), 0);
    assert_eq!(set.len(), 5);
    assert_eq!(drain_range(&mut set, 3, 3).count(), 0);
    assert_eq!(set.len(), 5);
}

#[test]
fn outside_untouched() {
    let mut set = set_from(&[1, 2, 3, 4, 5]);
    let removed: Vec<i32> = drain_range(&mut set, 2, 4).collect();
    assert_eq!(removed, vec![2]);
    assert_eq!(set.iter().copied().collect::<Vec<_>>(), vec![1, 3, 4, 5]);
}

#[test]
fn drop_early_keeps_unvisited() {
    let mut set = set_from(&[1, 2, 3, 4, 5, 6, 7]);
    {
        let mut iter = drain_range(&mut set, 1, 7);
        assert_eq!(iter.next(), Some(2));
    }
    assert!(!set.contains(&2));
    assert!(set.contains(&4));
    assert!(set.contains(&6));
    assert_eq!(set.len(), 6);
}

#[test]
fn negative_values() {
    let mut set = set_from(&[-5, -4, -3, -2, -1, 0]);
    let removed: Vec<i32> = drain_range(&mut set, -4, 0).collect();
    assert_eq!(removed, vec![-4, -2]);
    assert_eq!(
        set.iter().copied().collect::<Vec<_>>(),
        vec![-5, -3, -1, 0]
    );
}
