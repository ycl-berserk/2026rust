//! 同时取得三个互不相交的可变引用（依赖 Rust 1.86+ 稳定的 `slice::get_disjoint_mut`）。

/// 在 `values` 上同时取出三个互不相交的可变引用。
///
/// * 当 `a`、`b`、`c` **两两不同**且均 `< values.len()` 时，
///   返回 `Ok([&mut values[a], &mut values[b], &mut values[c]])`，
///   数组中引用的顺序与参数 `a`、`b`、`c` 的顺序一致。
/// * 否则（任一索引越界，或任意两个索引相同）返回
///   `Err(std::slice::GetDisjointMutError)`。
///
/// 本函数**不会 panic**，也**不使用 `unsafe`**：
/// 完全由标准库 [`std::slice::get_disjoint_mut`] 在编译期向借用检查器
/// 证明三个引用互不重叠，因此返回的三个 `&mut T` 可以同时使用。
///
/// [`std::slice::get_disjoint_mut`]: https://doc.rust-lang.org/std/primitive.slice.html#method.get_disjoint_mut
///
/// # Examples
///
/// ```
/// # use your_crate::three_mut;   // 实际使用时替换为你的 crate 名
/// let mut v = [10, 20, 30, 40];
/// if let Ok([x, y, z]) = three_mut(&mut v, 0, 2, 3) {
///     *x += 1;
///     *y += 2;
///     *z += 3;
/// }
/// assert_eq!(v, [11, 20, 32, 43]);
///
/// // 重复索引 / 越界索引：返回错误而不是 panic
/// assert!(three_mut(&mut v, 0, 0, 2).is_err());
/// assert!(three_mut(&mut v, 0, 1, 9).is_err());
/// ```
#[inline]
pub fn three_mut<T>(
    values: &mut [T],
    a: usize,
    b: usize,
    c: usize,
) -> Result<[&mut T; 3], std::slice::GetDisjointMutError> {
    // `get_disjoint_mut` 的语义恰好等价于题目要求：
    //   - 索引越界或任意两个索引相等 -> Err(GetDisjointMutError)（不 panic）
    //   - 否则 -> Ok([...])，元素顺序与索引顺序一致
    // 同时它返回的 `[&mut T; 3]` 已通过借用检查器验证互不重叠，
    // 因此三个引用可同时安全使用。
    values.get_disjoint_mut([a, b, c])
}
