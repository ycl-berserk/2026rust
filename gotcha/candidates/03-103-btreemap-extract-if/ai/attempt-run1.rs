//! 惰性抽取 `BTreeMap` 中 key 为奇数的项。
//!
//! 直接复用标准库 `BTreeMap::extract_if`，因此返回值就是
//! `std::collections::btree_map::ExtractIf`，行为完全由 std 保证：
//! * 每调用一次 `next()` 才按 key 升序移除并返回一个 `(key, value)`；
//! * 尚未迭代到的项（奇数或偶数）都保留在 map 中；
//! * 迭代器被提前 drop 时不会删除剩余项。

/// 判断 key 是否为奇数的谓词。
///
/// 这是一个普通的 `fn` 项，可以被强制转换成 `fn` 指针，
/// 从而精确满足返回类型中 `F = fn(&i32, &mut i32) -> bool` 的要求。
/// 注意对负奇数同样成立（`-3 % 2 == -1 != 0`）。
#[inline]
fn is_odd(key: &i32, _value: &mut i32) -> bool {
    key % 2 != 0
}

pub fn drain_odd(
    map: &mut std::collections::BTreeMap<i32, i32>,
) -> std::collections::btree_map::ExtractIf<
    '_,
    i32,
    i32,
    std::ops::RangeFull,
    fn(&i32, &mut i32) -> bool,
>
{
    // 把函数项显式强制转换为函数指针，使 `F` 精确为 `fn(&i32, &mut i32) -> bool`，
    // 而不是不可命名的函数项类型。
    let pred: fn(&i32, &mut i32) -> bool = is_odd;
    // `..` 的类型是 `std::ops::RangeFull`，与返回类型中的 `R` 一致。
    map.extract_if(.., pred)
}

#[cfg(test)]
mod tests {
    use super::drain_odd;
    use std::collections::BTreeMap;

    fn map_from(pairs: &[(i32, i32)]) -> BTreeMap<i32, i32> {
        pairs.iter().copied().collect()
    }

    #[test]
    fn empty_map() {
        let mut m: BTreeMap<i32, i32> = BTreeMap::new();
        assert_eq!(drain_odd(&mut m).collect::<Vec<_>>(), Vec::new());
        assert!(m.is_empty());
    }

    #[test]
    fn no_odd_keys() {
        let mut m = map_from(&[(2, 20), (4, 40), (-6, -60)]);
        assert_eq!(drain_odd(&mut m).collect::<Vec<_>>(), Vec::new());
        assert_eq!(m, map_from(&[(2, 20), (4, 40), (-6, -60)]));
    }

    #[test]
    fn all_odd_keys() {
        let mut m = map_from(&[(1, 10), (-3, -30), (5, 50)]);
        assert_eq!(
            drain_odd(&mut m).collect::<Vec<_>>(),
            vec![(-3, -30), (1, 10), (5, 50)]
        );
        assert!(m.is_empty());
    }

    #[test]
    fn mixed_ascending_and_lazy() {
        let mut m = map_from(&[(1, 10), (2, 20), (3, 30), (4, 40), (5, 50)]);
        let mut it = drain_odd(&mut m);
        assert_eq!(it.next(), Some((1, 10)));
        assert_eq!(it.next(), Some((3, 30)));
        // 提前 drop：剩下的奇数 5 必须留在 map 里。
        drop(it);
        assert_eq!(m, map_from(&[(2, 20), (4, 40), (5, 50)]));
    }

    #[test]
    fn drop_without_consuming() {
        let mut m = map_from(&[(1, 10), (2, 20), (3, 30)]);
        drop(drain_odd(&mut m));
        assert_eq!(m, map_from(&[(1, 10), (2, 20), (3, 30)]));
    }

    #[test]
    fn items_only_removed_when_yielded() {
        let mut m = map_from(&[(1, 10), (2, 20), (3, 30), (4, 40)]);
        {
            let mut it = drain_odd(&mut m);
            assert_eq!(it.next(), Some((1, 10)));
            // 此刻 map 中已不再有 1，其余项仍在。
            assert_eq!(m, map_from(&[(2, 20), (3, 30), (4, 40)]));
            assert_eq!(it.next(), Some((3, 30)));
        }
        assert_eq!(m, map_from(&[(2, 20), (4, 40)]));
    }
}
