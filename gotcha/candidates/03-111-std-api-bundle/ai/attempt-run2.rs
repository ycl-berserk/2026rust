//! `chunks3` / `drain_evens` / `three_mut`, each built on one of the newer
//! standard-library APIs:
//!
//! * [`slice::as_chunks`]        (stable since 1.88)
//! * [`Vec::extract_if`]         (stable since 1.87; type [`std::vec::ExtractIf`])
//! * [`slice::get_disjoint_mut`] (stable since 1.86; error [`std::slice::GetDisjointMutError`])
//!
//! No `unsafe`, no allocation outside of the data the caller already owns.

/// 从前往后把 `values` 切成 `[i32; 3]` 的整块，余数放在第二项。
///
/// - 空切片 → `(&[], &[])`
/// - 长度 < 3 → `(&[], values)`
/// - 恰好整除 → `(所有块, &[])`
///
/// 两个返回值都是对 `values` 的借用，不做任何分配，也不使用 `unsafe`。
pub fn chunks3(values: &[i32]) -> (&[[i32; 3]], &[i32]) {
    values.as_chunks::<3>()
}

/// [`Vec::extract_if`] 的过滤器。
///
/// 保持为裸 `fn` 指针，使返回类型精确等于
/// `std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool>`。
fn is_even(value: &mut i32) -> bool {
    // i32 的 `%` 是截断取模，负偶数也满足 `x % 2 == 0`。
    *value % 2 == 0
}

/// 惰性抽取偶数：每 `next()` 一次移除并返回一个偶数。
///
/// 未访问到的元素（包括偶数）全部保留在 `Vec` 中；迭代器提前 drop
/// 时不会删除任何剩余元素。
pub fn drain_evens(values: &mut Vec<i32>) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool> {
    values.extract_if(.., is_even as fn(&mut i32) -> bool)
}

/// 一次取出三个不相交的可变引用，顺序与 `a`、`b`、`c` 一致。
///
/// - `a`、`b`、`c` 两两不同且都 `< values.len()` 时返回 `Ok([&mut T; 3])`，
///   三个引用可同时使用。
/// - 索引重复、越界（含 `usize::MAX`）时返回 `Err`，绝不 panic。
pub fn three_mut<T>(
    values: &mut [T],
    a: usize,
    b: usize,
    c: usize,
) -> Result<[&mut T; 3], std::slice::GetDisjointMutError> {
    values.get_disjoint_mut([a, b, c])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks3_empty_short_and_exact() {
        let empty: &[i32] = &[];
        let (chunks, tail) = chunks3(empty);
        assert!(chunks.is_empty());
        assert!(tail.is_empty());

        let short: &[i32] = &[1, 2];
        let (chunks, tail) = chunks3(short);
        assert!(chunks.is_empty());
        let expected_tail: &[i32] = &[1, 2];
        assert_eq!(tail, expected_tail);

        let exact: &[i32] = &[1, 2, 3];
        let (chunks, tail) = chunks3(exact);
        let expected: &[[i32; 3]] = &[[1, 2, 3]];
        assert_eq!(chunks, expected);
        assert!(tail.is_empty());
    }

    #[test]
    fn chunks3_with_tail() {
        let v: &[i32] = &[1, 2, 3, 4, 5, 6, 7];
        let (chunks, tail) = chunks3(v);
        let expected: &[[i32; 3]] = &[[1, 2, 3], [4, 5, 6]];
        assert_eq!(chunks, expected);
        let expected_tail: &[i32] = &[7];
        assert_eq!(tail, expected_tail);
    }

    #[test]
    fn drain_evens_is_lazy_and_keeps_the_rest_on_drop() {
        let mut v = vec![1, 2, 3, 4, 5, 6];
        {
            let mut it = drain_evens(&mut v);
            assert_eq!(it.next(), Some(2));
            assert_eq!(it.next(), Some(4));
            // 提前 drop：未访问到的偶数 6 和所有奇数都留下
        }
        assert_eq!(v, vec![1, 3, 5, 6]);

        let mut w = vec![1, 2, 3, 4, 5, 6];
        let evens: Vec<i32> = drain_evens(&mut w).collect();
        assert_eq!(evens, vec![2, 4, 6]);
        assert_eq!(w, vec![1, 3, 5]);
    }

    #[test]
    fn three_mut_success_and_errors() {
        let mut v = vec![10, 20, 30, 40];
        {
            let [x, y, z] = three_mut(&mut v, 3, 0, 2).unwrap();
            *x = 1;
            *y = 2;
            *z = 3;
        }
        assert_eq!(v, vec![2, 20, 3, 1]);

        assert!(three_mut(&mut v, 0, 0, 1).is_err());
        assert!(three_mut(&mut v, 0, 1, 1).is_err());
        assert!(three_mut(&mut v, 0, 1, 4).is_err());
        assert!(three_mut(&mut v, usize::MAX, 0, 1).is_err());
    }
}
