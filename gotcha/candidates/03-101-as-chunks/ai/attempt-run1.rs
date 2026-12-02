//! 将切片按固定大小（3 个元素）分块，全程零堆分配、零 `unsafe`。
//!
//! 实现基于标准库在 Rust 1.88 稳定的 [`slice::as_chunks`] 与 [`slice::as_rchunks`]：
//! 二者都是安全 API，直接在原切片上重解释（`&[i32]` → `&[[i32; 3]]`），
//! 因此返回值的生命周期与 `values` 一致，且不产生任何分配。

/// 从前往后把 `values` 切成 `[i32; 3]` 的块。
///
/// 返回 `(chunks, remainder)`：
/// * `chunks`：尽量多的完整三元组，按原顺序排列；
/// * `remainder`：末尾不足 3 个的余数（可能是空切片）。
///
/// # 示例
///
/// ```
/// assert_eq!(
///     chunks3(&[1, 2, 3, 4, 5, 6, 7]),
///     (&[[1, 2, 3], [4, 5, 6]] as &[[i32; 3]], &[7] as &[i32])
/// );
/// ```
#[inline]
pub fn chunks3(values: &[i32]) -> (&[[i32; 3]], &[i32]) {
    values.as_chunks::<3>()
}

/// 从后往前把 `values` 切成 `[i32; 3]` 的块。
///
/// 返回 `(remainder, chunks)`：
/// * `remainder`：开头不足 3 个的余数（可能是空切片）；
/// * `chunks`：从后往前的完整三元组，但**块内部元素顺序不变**，
///   块的顺序也是从前往后（例如 `[2,3,4]` 在 `[5,6,7]` 之前）。
///
/// # 示例
///
/// ```
/// assert_eq!(
///     rchunks3(&[1, 2, 3, 4, 5, 6, 7]),
///     (&[1] as &[i32], &[[2, 3, 4], [5, 6, 7]] as &[[i32; 3]])
/// );
/// ```
#[inline]
pub fn rchunks3(values: &[i32]) -> (&[i32], &[[i32; 3]]) {
    values.as_rchunks::<3>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty() {
        assert_eq!(chunks3(&[]), (&[] as &[[i32; 3]], &[] as &[i32]));
        assert_eq!(rchunks3(&[]), (&[] as &[i32], &[] as &[[i32; 3]]));
    }

    #[test]
    fn shorter_than_chunk() {
        let v = [1, 2];
        assert_eq!(chunks3(&v), (&[] as &[[i32; 3]], &[1, 2] as &[i32]));
        assert_eq!(rchunks3(&v), (&[1, 2] as &[i32], &[] as &[[i32; 3]]));
    }

    #[test]
    fn exact_multiple() {
        let v = [1, 2, 3, 4, 5, 6];
        assert_eq!(
            chunks3(&v),
            (&[[1, 2, 3], [4, 5, 6]] as &[[i32; 3]], &[] as &[i32])
        );
        assert_eq!(
            rchunks3(&v),
            (&[] as &[i32], &[[1, 2, 3], [4, 5, 6]] as &[[i32; 3]])
        );
    }

    #[test]
    fn with_remainder() {
        let v = [1, 2, 3, 4, 5, 6, 7];
        assert_eq!(
            chunks3(&v),
            (&[[1, 2, 3], [4, 5, 6]] as &[[i32; 3]], &[7] as &[i32])
        );
        assert_eq!(
            rchunks3(&v),
            (&[1] as &[i32], &[[2, 3, 4], [5, 6, 7]] as &[[i32; 3]])
        );
    }

    #[test]
    fn borrows_from_input() {
        let v = vec![9, 8, 7, 6];
        let (c, r) = chunks3(&v);
        let (rr, rc) = rchunks3(&v);
        // 仍然可以使用原数据，说明没有转移所有权
        assert_eq!((c, r), (&[[9, 8, 7]] as &[[i32; 3]], &[6] as &[i32]));
        assert_eq!((rr, rc), (&[9] as &[i32], &[[8, 7, 6]] as &[[i32; 3]]));
        assert_eq!(v, vec![9, 8, 7, 6]);
    }
}
