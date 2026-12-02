//! std 新 API 三件套
//!
//! - [`chunks3`]：基于 [`slice::as_chunks`]（1.88 稳定）
//! - [`drain_evens`]：基于 [`Vec::extract_if`]（1.87 稳定）
//! - [`three_mut`]：基于 [`slice::get_disjoint_mut`]（1.86 稳定）
//!
//! 全程只用标准库，不含 `unsafe`，不分配堆内存（除 `Vec` 本身已有的存储）。

#![forbid(unsafe_code)]

/// 从前往后把切片切成 `[i32; 3]` 的块，余数放在第二项。
///
/// 返回值都借用自 `values`，不分配。
///
/// - 空切片 → `(&[], &[])`
/// - 长度小于 3 → `(&[], values)`
/// - 恰好整除 → `(所有整块, &[])`
pub fn chunks3(values: &[i32]) -> (&[[i32; 3]], &[i32]) {
    // `as_chunks::<3>()` 返回 `(&[[i32; 3]], &[i32])`：前缀是完整的 3 元素块，
    // 后缀是不足 3 个的余数；N != 0，永不 panic。
    values.as_chunks::<3>()
}

/// `ExtractIf` 需要一个 `fn(&mut i32) -> bool` 形式的谓词（函数指针）。
fn is_even(value: &mut i32) -> bool {
    // 取模对负数同样正确：-3 % 2 == -1（奇数），-4 % 2 == 0（偶数）。
    *value % 2 == 0
}

/// 惰性抽取所有偶数。
///
/// 返回标准库的 [`std::vec::ExtractIf`]：每 `next()` 才移除并返回一个偶数；
/// 尚未访问到的偶数和所有奇数都留在 `Vec` 里；提前 drop 迭代器不会丢失元素。
pub fn drain_evens(
    values: &mut Vec<i32>,
) -> std::vec::ExtractIf<'_, i32, fn(&mut i32) -> bool> {
    // 显式把 fn item 强制转换为 fn 指针，使返回类型中的 `fn(&mut i32) -> bool` 精确匹配。
    let predicate: fn(&mut i32) -> bool = is_even;
    values.extract_if(.., predicate)
}

/// 一次取出三个不相交的可变引用，顺序与 `a`、`b`、`c` 一致。
///
/// 索引重复或越界（含 `usize::MAX`）都返回 [`std::slice::GetDisjointMutError`]，
/// 不会 panic；返回的三个 `&mut T` 可以同时使用。
pub fn three_mut<T>(
    values: &mut [T],
    a: usize,
    b: usize,
    c: usize,
) -> Result<[&mut T; 3], std::slice::GetDisjointMutError> {
    // `get_disjoint_mut` 由标准库做重叠/越界检查，借用检查器负责可变性。
    values.get_disjoint_mut([a, b, c])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks3_edges() {
        let empty: [i32; 0] = [];
        assert_eq!(chunks3(&empty), (&[][..], &[][..]));

        let short = [1, 2];
        assert_eq!(chunks3(&short), (&[][..], &[1, 2][..]));

        let exact = [1, 2, 3, 4, 5, 6];
        let (c, r) = chunks3(&exact);
        assert_eq!(c, &[[1, 2, 3], [4, 5, 6]]);
        assert!(r.is_empty());

        let mixed = [1, 2, 3, 4, 5];
        let (c, r) = chunks3(&mixed);
        assert_eq!(c, &[[1, 2, 3]]);
        assert_eq!(r, &[4, 5]);
    }

    #[test]
    fn drain_evens_is_lazy() {
        let mut v = vec![1, 2, 3, 4, 5, 6, 7, 8];
        let mut it = drain_evens(&mut v);
        assert_eq!(it.next(), Some(2));
        // 只移除了第一个偶数，其余原样保留（位置被前移）。
        drop(it);
        assert_eq!(v, vec![1, 3, 4, 5, 6, 7, 8]);

        let evens: Vec<i32> = drain_evens(&mut v).collect();
        assert_eq!(evens, vec![4, 6, 8]);
        assert_eq!(v, vec![1, 3, 5, 7]);
    }

    #[test]
    fn three_mut_works() {
        let mut v = vec![10, 20, 30, 40];
        let [x, y, z] = three_mut(&mut v, 3, 0, 2).unwrap();
        *x += 1;
        *y += 2;
        *z += 3;
        assert_eq!(v, vec![12, 20, 33, 41]);

        assert!(three_mut(&mut v, 0, 0, 1).is_err());
        assert!(three_mut(&mut v, 0, 1, 4).is_err());
        assert!(three_mut(&mut v, usize::MAX, 1, 2).is_err());
    }
}
