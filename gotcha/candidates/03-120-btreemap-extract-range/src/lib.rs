//! 1.91 的 `BTreeMap::extract_if(range, pred)`，只处理 `[lo, hi)`。

use std::collections::BTreeMap;
use std::ops::Range;

fn is_odd(key: &i32, _value: &mut i32) -> bool {
    key % 2 != 0
}

pub fn drain_range(
    map: &mut BTreeMap<i32, i32>,
    lo: i32,
    hi: i32,
) -> std::collections::btree_map::ExtractIf<
    '_,
    i32,
    i32,
    Range<i32>,
    fn(&i32, &mut i32) -> bool,
> {
    map.extract_if(lo..hi, is_odd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_touches_range() {
        let mut map: BTreeMap<i32, i32> = (0..10).map(|key| (key, key * 10)).collect();
        let removed: Vec<i32> = drain_range(&mut map, 3, 8).map(|(key, _)| key).collect();
        assert_eq!(removed, vec![3, 5, 7]);
        assert_eq!(
            map.keys().copied().collect::<Vec<_>>(),
            vec![0, 1, 2, 4, 6, 8, 9]
        );
    }
}
