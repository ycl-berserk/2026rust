//! 用 1.91 的 `BTreeMap::extract_if(range, pred)` 惰性抽取奇数 key。

use std::collections::BTreeMap;

fn is_odd(key: &i32, _value: &mut i32) -> bool {
    key % 2 != 0
}

pub fn drain_odd(
    map: &mut BTreeMap<i32, i32>,
) -> std::collections::btree_map::ExtractIf<
    '_,
    i32,
    i32,
    std::ops::RangeFull,
    fn(&i32, &mut i32) -> bool,
> {
    map.extract_if(.., is_odd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drains_odds_in_key_order() {
        let mut map: BTreeMap<i32, i32> = (0..6).map(|key| (key, key * 10)).collect();
        let removed: Vec<(i32, i32)> = drain_odd(&mut map).collect();
        assert_eq!(removed, vec![(1, 10), (3, 30), (5, 50)]);
        assert_eq!(map.keys().copied().collect::<Vec<_>>(), vec![0, 2, 4]);
    }
}
