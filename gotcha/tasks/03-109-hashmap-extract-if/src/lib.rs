//! 用 1.88 的 `HashMap::extract_if(pred)` 惰性抽取奇数 key。

use std::collections::HashMap;

fn is_odd(key: &i32, _value: &mut i32) -> bool {
    key % 2 != 0
}

pub fn drain_odd(
    map: &mut HashMap<i32, i32>,
) -> std::collections::hash_map::ExtractIf<'_, i32, i32, fn(&i32, &mut i32) -> bool> {
    map.extract_if(is_odd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drains_all_odds() {
        let mut map: HashMap<i32, i32> = (0..6).map(|key| (key, key * 10)).collect();
        let removed: Vec<i32> = drain_odd(&mut map).map(|(key, _)| key).collect();
        assert_eq!(removed.len(), 3);
        assert!(map.keys().all(|key| key % 2 == 0));
    }
}
