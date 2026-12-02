use std::collections::BTreeMap;
use task::drain_range;

fn map_from(keys: &[i32]) -> BTreeMap<i32, i32> {
    keys.iter().map(|&key| (key, key * 10)).collect()
}

#[test]
fn sub_range_only() {
    let mut map = map_from(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    let removed: Vec<(i32, i32)> = drain_range(&mut map, 3, 8).collect();
    assert_eq!(removed, vec![(3, 30), (5, 50), (7, 70)]);
    assert_eq!(
        map.keys().copied().collect::<Vec<_>>(),
        vec![0, 1, 2, 4, 6, 8, 9]
    );
}

#[test]
fn reversed_range_is_empty_and_no_panic() {
    let mut map = map_from(&[1, 2, 3, 4, 5]);
    assert_eq!(drain_range(&mut map, 5, 2).count(), 0);
    assert_eq!(map.len(), 5);

    assert_eq!(drain_range(&mut map, 3, 3).count(), 0);
    assert_eq!(map.len(), 5);
}

#[test]
fn outside_range_untouched() {
    let mut map = map_from(&[1, 2, 3, 4, 5]);
    let removed: Vec<i32> = drain_range(&mut map, 2, 4).map(|(key, _)| key).collect();
    assert_eq!(removed, vec![3]);
    assert_eq!(map.keys().copied().collect::<Vec<_>>(), vec![1, 2, 4, 5]);
}

#[test]
fn drop_early_keeps_unvisited() {
    let mut map = map_from(&[1, 2, 3, 4, 5, 6, 7]);
    {
        let mut iter = drain_range(&mut map, 1, 7);
        assert_eq!(iter.next(), Some((1, 10)));
    }
    assert!(!map.contains_key(&1));
    assert!(map.contains_key(&3));
    assert!(map.contains_key(&5));
    assert!(map.contains_key(&7));
    assert_eq!(map.len(), 6);
}

#[test]
fn negative_keys() {
    let mut map = map_from(&[-5, -4, -3, -2, -1, 0]);
    let removed: Vec<i32> = drain_range(&mut map, -4, 0).map(|(key, _)| key).collect();
    assert_eq!(removed, vec![-3, -1]);
    assert_eq!(map.keys().copied().collect::<Vec<_>>(), vec![-5, -4, -2, 0]);
}

#[test]
fn missing_range() {
    let mut map = map_from(&[10, 12, 14]);
    assert_eq!(drain_range(&mut map, 0, 5).count(), 0);
    assert_eq!(map.len(), 3);
}
