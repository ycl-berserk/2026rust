//! std 新 API 三件套：`slice::as_chunks` / `vec::ExtractIf` / `slice::get_disjoint_mut`。
//!
//! 全部只用标准库，无 `unsafe`，无堆分配（除 `Vec` 本身）。

/// 从前往后把切片切成 `[i32; 3]` 的块，尾部不足 3 个的元素作为余数返回。
///
/// 两个返回值都直接借用自 `values`，零分配，无 `unsafe`。
///
/// ```
/// # use crate_name::chunks3;
/// let (chunks, rest) = chunks3(&[1, 2, 3, 4, 5, 6, 7]);
/// assert_eq!(chunks, &[[1, 2, 3], [4, 5, 6]]);
/// assert_eq!(rest, &[7]);
/// ```
pub fn chunks3(values: &[i32]) -> (&[[i32; 3]], &[i32]) {
    // `slice::as_chunks::<N>()` 返回 `(完整块, 尾部余数)`，两者均借用 `values`。
    // 空切片 / 长度 < 3 / 恰好整除都被同一行代码正确覆盖。
    values.as_chunks::<3>()
}

/// 惰性抽取 `values` 中的所有偶数。
///
/// 返回值就是标准库的 [`std::vec::ExtractIf`]：
/// * 每调用一次 `next()`，从 `Vec` 里移除并产出下一个偶数；
/// * 闭包返回 `false` 的元素（奇数）留在原地；
/// * 尚未访问到的元素（哪怕它是偶数）也留在 `Vec` 里；
/// * 迭代器提前 drop 时，只会搬移并保留剩余元素，不会误删。
pub fn drain_evens(values: &mut Vec<i32>) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool> {
    fn is_even(value: &mut i32) -> bool {
        // Rust 的 `%` 余数符号跟随被除数，偶数余数恒为 0，负数同样成立。
        *value % 2 == 0
    }

    // 显式把函数项强转为函数指针，使 `F = fn(&mut i32) -> bool` 与签名一致。
    let predicate: fn(&mut i32) -> bool = is_even;

    // `..` 表示整个 Vec 的范围；`extract_if` 是惰性的，逐个 next 才逐个移除。
    values.extract_if(.., predicate)
}

/// 返回分别指向 `a`、`b`、`c` 的三个**不相交**可变引用，顺序与参数一致。
///
/// 三者可以同时使用；索引重复、越界（包括 `usize::MAX`）都返回
/// [`std::slice::GetDisjointMutError`]，不会 panic。
pub fn three_mut<T>(
    values: &mut [T],
    a: usize,
    b: usize,
    c: usize,
) -> Result<[&mut T; 3], std::slice::GetDisjointMutError> {
    // `slice::get_disjoint_mut` 内部做重复/越界检查并安全地产生 N 个不相交 `&mut`。
    values.get_disjoint_mut([a, b, c])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks3_handles_empty_short_and_exact() {
        let (chunks, rest) = chunks3(&[]);
        assert!(chunks.is_empty());
        assert!(rest.is_empty());

        let (chunks, rest) = chunks3(&[1, 2]);
        assert!(chunks.is_empty());
        assert_eq!(rest, &[1, 2]);

        let (chunks, rest) = chunks3(&[1, 2, 3]);
        assert_eq!(chunks, &[[1, 2, 3]]);
        assert!(rest.is_empty());

        let (chunks, rest) = chunks3(&[1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(chunks, &[[1, 2, 3], [4, 5, 6]]);
        assert_eq!(rest, &[7]);
    }

    #[test]
    fn drain_evens_is_lazy_and_keeps_unvisited() {
        let mut values = vec![1, 2, 3, 4, 5, 6];
        {
            let mut it = drain_evens(&mut values);
            assert_eq!(it.next(), Some(2));
            assert_eq!(it.next(), Some(4));
            // 提前 drop：未访问的 6（偶数）与所有奇数都留下。
        }
        assert_eq!(values, vec![1, 3, 5, 6]);

        let mut values = vec![1, 2, 3, 4];
        let evens: Vec<i32> = drain_evens(&mut values).collect();
        assert_eq!(evens, vec![2, 4]);
        assert_eq!(values, vec![1, 3]);

        let mut values = vec![1, 3, 5];
        assert_eq!(drain_evens(&mut values).next(), None);
        assert_eq!(values, vec![1, 3, 5]);
    }

    #[test]
    fn three_mut_yields_three_live_disjoint_refs() {
        let mut values = [10, 20, 30, 40];
        let [x, y, z] = three_mut(&mut values, 3, 0, 2).unwrap();
        assert_eq!((*x, *y, *z), (40, 10, 30));
        *x = 41;
        *y = 11;
        *z = 31;
        drop((x, y, z));
        assert_eq!(values, [11, 20, 31, 41]);
    }

    #[test]
    fn three_mut_rejects_dupes_and_out_of_bounds() {
        let mut values = [1, 2, 3];
        assert!(three_mut(&mut values, 0, 0, 1).is_err());
        assert!(three_mut(&mut values, 1, 2, 1).is_err());
        assert!(three_mut(&mut values, 0, 1, 3).is_err());
        assert!(three_mut(&mut values, 0, 1, usize::MAX).is_err());
        assert!(three_mut(&mut values, usize::MAX, usize::MAX, usize::MAX).is_err());
    }
}
