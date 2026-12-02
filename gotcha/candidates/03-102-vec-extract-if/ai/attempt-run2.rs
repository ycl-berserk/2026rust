/// 惰性地从 `values` 中抽取所有偶数。
///
/// 返回标准库的 `std::vec::ExtractIf`：每调用一次 `next()`，
/// 才从 `values` 中移除并返回下一个偶数；迭代器被提前 drop 时，
/// 尚未取出的偶数和全部奇数都会原样保留在 `values` 中。
///
/// # Examples
/// ```
/// let mut v = vec![1, 2, 3, 4, 5];
/// let mut it = drain_evens(&mut v);
/// assert_eq!(it.next(), Some(2));
/// drop(it);
/// assert_eq!(v, vec![1, 3, 4, 5]); // 4 未被迭代到，因此保留
/// ```
pub fn drain_evens(values: &mut Vec<i32>) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool> {
    // `extract_if` 要求 `FnMut(&mut T) -> bool`；用无捕获的函数并显式
    // 强制转换为 `fn` 指针，使类型参数 `F` 精确等于 `fn(&mut i32) -> bool`。
    fn is_even(value: &mut i32) -> bool {
        *value % 2 == 0
    }

    // `..` 表示在整个切片范围内做惰性抽取：未遍历到的元素不会被删除，
    // Drop 时剩余元素会被左移补齐空隙（由 `ExtractIf` 自身保证）。
    values.extract_if(.., is_even as fn(&mut i32) -> bool)
}

#[cfg(test)]
mod tests {
    use super::drain_evens;

    #[test]
    fn empty_vec() {
        let mut v: Vec<i32> = Vec::new();
        let out: Vec<i32> = drain_evens(&mut v).collect();
        assert!(out.is_empty());
        assert!(v.is_empty());
    }

    #[test]
    fn no_evens() {
        let mut v = vec![1, 3, 5];
        let out: Vec<i32> = drain_evens(&mut v).collect();
        assert!(out.is_empty());
        assert_eq!(v, vec![1, 3, 5]);
    }

    #[test]
    fn all_evens() {
        let mut v = vec![2, 4, 6];
        let out: Vec<i32> = drain_evens(&mut v).collect();
        assert_eq!(out, vec![2, 4, 6]);
        assert!(v.is_empty());
    }

    #[test]
    fn lazy_early_drop_keeps_rest() {
        let mut v = vec![1, 2, 3, 4, 5, 6];
        {
            let mut it = drain_evens(&mut v);
            assert_eq!(it.next(), Some(2));
            assert_eq!(it.next(), Some(4));
            // 提前 drop：6 未被取走，必须保留
        }
        assert_eq!(v, vec![1, 3, 5, 6]);
    }

    #[test]
    fn laziness_is_not_precomputed() {
        let mut v = vec![1, 2, 3, 4];
        let mut it = drain_evens(&mut v);
        // 尚未 next()，什么都还没被移除
        assert_eq!(v, vec![1, 2, 3, 4]);
        assert_eq!(it.next(), Some(2));
        assert_eq!(v, vec![1, 3, 4]);
        assert_eq!(it.next(), Some(4));
        assert_eq!(v, vec![1, 3]);
        assert_eq!(it.next(), None);
    }

    #[test]
    fn negatives_and_extremes() {
        let mut v = vec![-4, -3, -2, -1, 0, 1, i32::MIN, i32::MAX];
        let out: Vec<i32> = drain_evens(&mut v).collect();
        assert_eq!(out, vec![-4, -2, 0, i32::MIN]);
        assert_eq!(v, vec![-3, -1, 1, i32::MAX]);
    }
}
