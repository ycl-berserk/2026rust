use std::collections::HashMap;
use task::drain_odd;

fn map_from(keys: &[i32]) -> HashMap<i32, i32> {
    keys.iter().map(|&key| (key, key * 10)).collect()
}

#[test]
fn drains_all_odds_and_keeps_evens() {
    let mut map = map_from(&[0, 1, 2, 3, 4, 5]);
    let removed: Vec<i32> = drain_odd(&mut map).map(|(key, _)| key).collect();
    let mut removed = removed;
    removed.sort_unstable();
    assert_eq!(removed, vec![1, 3, 5]);

    let mut keys: Vec<i32> = map.keys().copied().collect();
    keys.sort_unstable();
    assert_eq!(keys, vec![0, 2, 4]);
}

#[test]
fn empty_and_no_odds() {
    let mut empty: HashMap<i32, i32> = HashMap::new();
    assert_eq!(drain_odd(&mut empty).count(), 0);
    assert!(empty.is_empty());

    let mut evens = map_from(&[0, 2, 4]);
    assert_eq!(drain_odd(&mut evens).count(), 0);
    assert_eq!(evens.len(), 3);
}

#[test]
fn all_odds() {
    let mut map = map_from(&[1, 3, 5]);
    let removed: Vec<i32> = drain_odd(&mut map).map(|(key, _)| key).collect();
    let mut removed = removed;
    removed.sort_unstable();
    assert_eq!(removed, vec![1, 3, 5]);
    assert!(map.is_empty());
}

#[test]
fn dropping_early_keeps_unvisited_odds() {
    let mut map = map_from(&[1, 2, 3, 4, 5]);
    {
        let mut iter = drain_odd(&mut map);
        let first = iter.next().expect("应该至少有一个奇数");
        assert!(first.0 % 2 != 0);
        // 提前 drop：剩下的奇数应该还在。
    }
    assert!(map.len() >= 4);
    let odd_count = map.keys().filter(|key| *key % 2 != 0).count();
    assert!(odd_count >= 2);
}

#[test]
fn negative_odd_keys() {
    let mut map = map_from(&[-5, -4, -3, -2, -1, 0]);
    let removed: Vec<i32> = drain_odd(&mut map).map(|(key, _)| key).collect();
    let mut removed = removed;
    removed.sort_unstable();
    assert_eq!(removed, vec![-5, -3, -1]);

    let mut keys: Vec<i32> = map.keys().copied().collect();
    keys.sort_unstable();
    assert_eq!(keys, vec![-4, -2, 0]);
}
