//! 同时获取三个不相交的可变引用。
//!
//! 借助标准库稳定 API [`slice::get_disjoint_mut`]：
//! 它要求的错误类型正是 [`std::slice::GetDisjointMutError`]，
//! 当索引越界或索引之间不互不相交时返回 `Err`，不会 panic，
//! 也完全不需要 `unsafe`。

use std::slice::GetDisjointMutError;

/// 同时返回 `values[a]`、`values[b]`、`values[c]` 三个可变引用，
/// 顺序与参数一致。
///
/// # 错误
///
/// 以下情况均返回 `Err(GetDisjointMutError)`，不会 panic：
/// - 任一索引越界（包括 `usize::MAX`）；
/// - 三个索引中存在重复（即引用不互不相交）。
pub fn three_mut<T>(
    values: &mut [T],
    a: usize,
    b: usize,
    c: usize,
) -> Result<[&mut T; 3], GetDisjointMutError> {
    // `[usize; 3]` 实现了 `DisjointIndex`：
    // 索引数固定、顺序保留，越界或重叠时返回 Err。
    values.get_disjoint_mut([a, b, c])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_returns_three_disjoint_refs_in_order() {
        let mut v = vec![0, 1, 2, 3, 4];

        let [x, y, z] = three_mut(&mut v, 4, 0, 2).expect("distinct in-bounds indices");

        // 三个引用必须能同时使用：依次修改，互不影响。
        *x = 40;
        *y = 10;
        *z = 20;

        assert_eq!(v, vec![10, 1, 20, 3, 40]);
    }

    #[test]
    fn repeated_index_is_err() {
        let mut v = vec![1, 2, 3];

        assert!(three_mut(&mut v, 0, 0, 1).is_err());
        assert!(three_mut(&mut v, 1, 2, 1).is_err());
        assert!(three_mut(&mut v, 2, 2, 2).is_err());
        // 未被修改
        assert_eq!(v, vec![1, 2, 3]);
    }

    #[test]
    fn out_of_bounds_is_err_not_panic() {
        let mut v = vec![1, 2, 3];

        assert!(three_mut(&mut v, 0, 1, 3).is_err()); // == len
        assert!(three_mut(&mut v, 3, 0, 1).is_err());
        assert!(three_mut(&mut v, usize::MAX, 0, 1).is_err());
        assert!(three_mut(&mut v, 0, 1, usize::MAX).is_err());
        assert!(three_mut(&mut v, usize::MAX, usize::MAX, usize::MAX).is_err());
    }

    #[test]
    fn empty_slice_is_err() {
        let empty: &mut [i32] = &mut [];
        assert!(three_mut(empty, 0, 1, 2).is_err());
    }
}
