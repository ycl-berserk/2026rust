//! 惰性抽取偶数（基于标准库 `Vec::extract_if`）。

/// 从 `values` 中**惰性**地抽取所有偶数，返回标准库的
/// [`std::vec::ExtractIf`] 迭代器。
///
/// 行为保证：
///
/// * 每调用一次 `next()`，才会从 `values` 中移除并取出一个偶数；
/// * 没被迭代到的偶数、以及全部奇数，都留在 `values` 中；
/// * 若迭代器提前被 drop，剩余的偶数同样不会被删除
///   （`ExtractIf` 的 `Drop` 实现会把未处理的元素原样搬回并恢复长度）；
/// * 空 `Vec`、没有偶数、全部是偶数都正确。
///
/// 说明：`i32` 的 `%` 结果符号跟随被除数，因此负偶数同样满足
/// `*value % 2 == 0`（例如 `-4 % 2 == 0`），对负数同样正确。
pub fn drain_evens(values: &mut Vec<i32>) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool> {
    // 显式写成函数指针类型，正好匹配 `ExtractIf<'_, i32, fn(&mut i32) -> bool>`
    // 里的 `F`，无需任何额外包装或 `unsafe`。
    let is_even: fn(&mut i32) -> bool = |value| *value % 2 == 0;

    // `ExtractIf` 本身就是惰性的：这里不移动任何元素，
    // 只有 `next()` / `Drop` 时才会改动 `values`。
    values.extract_if(.., is_even)
}

#[cfg(test)]
mod tests {
    use super::drain_evens;

    #[test]
    fn empty_vec() {
        let mut v: Vec<i32> = Vec::new();
        assert_eq!(drain_evens(&mut v).collect::<Vec<i32>>(), Vec::<i32>::new());
        assert_eq!(v, Vec::<i32>::new());
    }

    #[test]
    fn no_evens() {
        let mut v = vec![1, 3, -5, 7];
        assert_eq!(drain_evens(&mut v).collect::<Vec<i32>>(), Vec::<i32>::new());
        assert_eq!(v, vec![1, 3, -5, 7]);
    }

    #[test]
    fn all_evens() {
        let mut v = vec![2, -4, 0, 6];
        assert_eq!(drain_evens(&mut v).collect::<Vec<i32>>(), vec![2, -4, 0, 6]);
        assert!(v.is_empty());
    }

    #[test]
    fn mixed_with_negatives() {
        let mut v = vec![1, 2, 3, -4, 5, 6, -7, 0];
        assert_eq!(drain_evens(&mut v).collect::<Vec<i32>>(), vec![2, -4, 6, 0]);
        assert_eq!(v, vec![1, 3, 5, -7]);
    }

    #[test]
    fn laziness_keeps_rest_on_early_drop() {
        let mut v = vec![1, 2, 3, 4, 5, 6, 7];

        {
            let mut it = drain_evens(&mut v);
            // 迭代一次只移除一个偶数，其余保持不动
            assert_eq!(it.next(), Some(2));
            assert_eq!(v, vec![1, 3, 4, 5, 6, 7]);
            assert_eq!(it.next(), Some(4));
            assert_eq!(v, vec![1, 3, 5, 6, 7]);
            // 提前 drop：剩余偶数 6 必须留在原地
        }

        assert_eq!(v, vec![1, 3, 5, 6, 7]);
    }

    #[test]
    fn partial_then_finish() {
        let mut v = vec![2, 4, 6];
        let taken: Vec<i32> = {
            let mut it = drain_evens(&mut v);
            let first = it.next();
            assert_eq!(first, Some(2));
            it.collect()
        };
        assert_eq!(taken, vec![4, 6]);
        assert!(v.is_empty());
    }
}
