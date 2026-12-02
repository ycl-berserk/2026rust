//! 惰性抽取 `HashMap` 中 key 为奇数的条目。
//!
//! 返回的是标准库的 [`std::collections::hash_map::ExtractIf`]：
//! 每次 `next()` 才真正从 map 中移除并产出一个 `(key, value)`；
//! 迭代器被提前 drop 时，剩余的条目（奇、偶）都会留在 map 中。

use std::collections::hash_map::ExtractIf;
use std::collections::HashMap;

/// 从 `map` 中惰性抽取所有 key 为奇数的项。
///
/// * 被 `next()` 拉取到的奇数项会从 `map` 中移除并返回；
/// * 还没被拉取到的奇数项、以及全部偶数项都保留在 `map` 中；
/// * 迭代器提前 drop 时不会多删除任何项（`ExtractIf` 的 drop 行为即如此）。
pub fn drain_odd(
    map: &mut HashMap<i32, i32>,
) -> ExtractIf<'_, i32, i32, fn(&i32, &mut i32) -> bool> {
    /// 过滤谓词：key 为奇数（用 `% 2 != 0` 判断，负数也正确，如 `-3 % 2 == -1`）。
    fn is_odd(key: &i32, _value: &mut i32) -> bool {
        *key % 2 != 0
    }

    // `HashMap::extract_if` 是惰性的：构造时不删除任何元素。
    // 显式转换为函数指针，以满足返回类型中的 `fn(&i32, &mut i32) -> bool`。
    map.extract_if(is_odd as fn(&i32, &mut i32) -> bool)
}
