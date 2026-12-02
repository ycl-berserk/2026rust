//! 按区间惰性抽取偶数
//!
//! [`drain_range_evens`] 的行为：
//!
//! 1. `start`、`end` 先各自截断到 `values.len()`；
//! 2. 只处理下标区间 `[start, end)` 内的元素，区间外元素完全不动；
//! 3. 返回标准库的 [`std::vec::ExtractIf`]，惰性移除区间内的偶数；
//! 4. `start >= end` 时返回空迭代器，不 panic、不删除任何元素；
//! 5. 迭代器提前 drop 时，尚未访问到的元素（含偶数）原样留在 `Vec` 中。

/// `ExtractIf` 的谓词：返回 `true` 表示移除该元素。
///
/// 偶数判定使用取模，天然覆盖负数（`-2 % 2 == 0`、`-3 % 2 != 0`）。
#[inline]
fn is_even(value: &mut i32) -> bool {
    *value % 2 == 0
}

/// 惰性移除下标区间 `[start, end)` 内的偶数，并逐个产出被移除的元素。
///
/// * 越界的 `start` / `end` 会被截断到 `values.len()`；
/// * 区间之外的元素从不被谓词访问，也从不被移除；
/// * 迭代器是惰性的：只有 `next()` 走到的元素才会被判定；
/// * 迭代器被提前 drop 时，未访问到的元素原样保留在 `Vec` 中；
/// * `start >= end`（含截断之后）时返回空迭代器，不 panic、不删除任何元素。
///
/// ```
/// let mut v = vec![1, 2, 3, 4, 5, 6, 7, 8];
/// let removed: Vec<i32> = drain_range_evens(&mut v, 2, 6).collect();
/// assert_eq!(removed, vec![4, 6]);
/// assert_eq!(v, vec![1, 2, 3, 5, 7, 8]);
/// ```
pub fn drain_range_evens(
    values: &mut Vec<i32>,
    start: usize,
    end: usize,
) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool> {
    let len = values.len();

    // 1. 把 start、end 各自截断到 values.len()。
    let start = start.min(len);
    let end = end.min(len);

    // 2 / 4. 空区间退化成一个合法的空 range（start == end），
    //        既不会让 extract_if 因 start > end 而 panic，也不会删除任何元素。
    let range = if start >= end { end..end } else { start..end };

    // 3. 直接把区间交给 Vec::extract_if：
    //    - 区间外元素完全不被访问/移除；
    //    - 只有被 next() 访问到的元素才会执行谓词（惰性）；
    //    - ExtractIf 的 Drop 会把未访问元素原样移回 Vec。
    values.extract_if(range, is_even as fn(&mut i32) -> bool)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_only_evens_inside_range() {
        let mut v = vec![1, 2, 3, 4, 5, 6, 7, 8];
        let removed: Vec<i32> = drain_range_evens(&mut v, 2, 6).collect();
        assert_eq!(removed, vec![4, 6]);
        assert_eq!(v, vec![1, 2, 3, 5, 7, 8]);
    }

    #[test]
    fn handles_negative_numbers() {
        let mut v = vec![-3, -2, -1, 0, 3];
        let removed: Vec<i32> = drain_range_evens(&mut v, 0, 5).collect();
        assert_eq!(removed, vec![-2, 0]);
        assert_eq!(v, vec![-3, -1, 3]);
    }

    #[test]
    fn clamps_start_and_end_to_len() {
        let mut v = vec![2, 3, 4];
        let removed: Vec<i32> = drain_range_evens(&mut v, 1, 100).collect();
        assert_eq!(removed, vec![4]);
        assert_eq!(v, vec![2, 3]);

        let mut v = vec![2, 3, 4];
        let removed: Vec<i32> = drain_range_evens(&mut v, 100, 200).collect();
        assert!(removed.is_empty());
        assert_eq!(v, vec![2, 3, 4]);
    }

    #[test]
    fn empty_or_reversed_range_is_noop() {
        let mut v = vec![2, 4, 6];
        assert_eq!(drain_range_evens(&mut v, 1, 1).count(), 0);
        assert_eq!(drain_range_evens(&mut v, 3, 1).count(), 0);
        assert_eq!(drain_range_evens(&mut v, 9, 2).count(), 0);
        assert_eq!(v, vec![2, 4, 6]);
    }

    #[test]
    fn early_drop_keeps_unvisited_evens() {
        let mut v = vec![1, 2, 4, 6, 8];
        {
            let mut it = drain_range_evens(&mut v, 0, 5);
            assert_eq!(it.next(), Some(2));
            assert_eq!(it.next(), Some(4));
            // 提前 drop：6、8 未被访问，必须原样留下。
        }
        assert_eq!(v, vec![1, 6, 8]);

        // 完全不消费就 drop：一个元素都不动。
        let mut v = vec![2, 4, 6];
        drop(drain_range_evens(&mut v, 0, 3));
        assert_eq!(v, vec![2, 4, 6]);
    }

    #[test]
    fn lazy_predicate_calls() {
        let mut v = vec![2, 4, 6];
        let mut it = drain_range_evens(&mut v, 0, 3);
        assert_eq!(it.next(), Some(2)); // 只走到下标 0
        drop(it);
        assert_eq!(v, vec![4, 6]); // 4、6 未访问，保留
    }
}
