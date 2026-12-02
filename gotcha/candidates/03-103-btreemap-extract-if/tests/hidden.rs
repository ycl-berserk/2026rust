use std::collections::BTreeMap;
use task::drain_odd;

fn map_from(keys: &[i32]) -> BTreeMap<i32, i32> {
    keys.iter().map(|&key| (key, key * 10)).collect()
}

#[test]
fn drains_odds_in_ascending_key_order() {
    let mut map = map_from(&[5, 1, 4, 2, 3, 0]);
    let removed: Vec<(i32, i32)> = drain_odd(&mut map).collect();
    assert_eq!(removed, vec![(1, 10), (3, 30), (5, 50)]);
    assert_eq!(map.keys().copied().collect::<Vec<_>>(), vec![0, 2, 4]);
}

#[test]
fn empty_and_no_odds() {
    let mut empty: BTreeMap<i32, i32> = BTreeMap::new();
    assert_eq!(drain_odd(&mut empty).count(), 0);
    assert!(empty.is_empty());

    let mut evens = map_from(&[0, 2, 4, 6]);
    assert_eq!(drain_odd(&mut evens).count(), 0);
    assert_eq!(evens.len(), 4);
}

#[test]
fn all_odds() {
    let mut map = map_from(&[1, 3, 5]);
    let removed: Vec<i32> = drain_odd(&mut map).map(|(key, _)| key).collect();
    assert_eq!(removed, vec![1, 3, 5]);
    assert!(map.is_empty());
}

#[test]
fn dropping_early_keeps_unvisited_odds() {
    let mut map = map_from(&[1, 2, 3, 4, 5]);
    {
        let mut iter = drain_odd(&mut map);
        assert_eq!(iter.next(), Some((1, 10)));
        // 提前 drop：3 和 5 应该还在。
    }
    assert!(map.contains_key(&1) == false);
    assert!(map.contains_key(&3));
    assert!(map.contains_key(&5));
    assert_eq!(map.len(), 4);
}

#[test]
fn negative_odd_keys() {
    let mut map = map_from(&[-5, -4, -3, -2, -1, 0]);
    let removed: Vec<i32> = drain_odd(&mut map).map(|(key, _)| key).collect();
    assert_eq!(removed, vec![-5, -3, -1]);
    assert_eq!(
        map.keys().copied().collect::<Vec<_>>(),
        vec![-4, -2, 0]
    );
}
