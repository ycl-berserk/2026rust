//! 无符号整数与有符号整数的减法。
//!
//! 这里的五个函数在语义上与标准库的
//! `u64::checked_sub_signed` / `u64::saturating_sub_signed` /
//! `u64::wrapping_sub_signed` / `u64::overflowing_sub_signed` /
//! `u64::checked_signed_diff` 完全一致，且全部是 `const fn`。
//!
//! 实现思路：把 `a`（`u64`）和 `b`（`i64`）都提升到 `i128` 后做减法，
//! 得到数学意义上的精确差值 `d = a - b`，其范围落在
//! `[-2^63 - (2^64 - 1), 2^64 - 1 + 2^63]` 之间，绝不会溢出 `i128`。
//! 之后各函数再按各自的语义做范围判断或按 2^64 截断回绕。
//!
//! 全程只使用基本整数类型与算术运算，不含 `unsafe`，不会 panic，
//! 并且可以在 `const` 上下文中调用。

/// 在 `i128` 中精确计算 `a - b`（数学意义上的差，不可能溢出 `i128`）。
const fn diff_u64_i64(a: u64, b: i64) -> i128 {
    (a as i128) - (b as i128)
}

/// 在 `i128` 中精确计算 `a - b`（两者都是 `u64`）。
const fn diff_u64_u64(a: u64, b: u64) -> i128 {
    (a as i128) - (b as i128)
}

/// 精确差值按 2^64 回绕后的值。
const fn wrap_u64(d: i128) -> u64 {
    // 整数 `as` 转换只截断高位（取低 64 位），即对 2^64 取模，
    // 对负数同样按二补码位模式取模，永不 panic。
    d as u64
}

/// 检查 `d` 是否能表示为 `u64`。
const fn fits_u64(d: i128) -> bool {
    d >= 0 && d <= u64::MAX as i128
}

/// 检查 `d` 是否能表示为 `i64`。
const fn fits_i64(d: i128) -> bool {
    d >= i64::MIN as i128 && d <= i64::MAX as i128
}

/// 计算 `a - b`，返回 `Some(result)`；若结果无法用 `u64` 表示（下溢或上溢）
/// 则返回 `None`。等价于 `u64::checked_sub_signed`。
///
/// # 示例
///
/// ```
/// assert_eq!(checked_sub_u64(1, 2), None);
/// assert_eq!(checked_sub_u64(1, -2), Some(3));
/// assert_eq!(checked_sub_u64(u64::MAX - 2, -2), Some(u64::MAX));
/// assert_eq!(checked_sub_u64(u64::MAX - 2, -3), None);
/// ```
pub const fn checked_sub_u64(a: u64, b: i64) -> Option<u64> {
    let d = diff_u64_i64(a, b);
    if fits_u64(d) {
        Some(wrap_u64(d))
    } else {
        None
    }
}

/// 计算 `a - b`，结果饱和：下溢时取 `0`，上溢时取 `u64::MAX`。
/// 等价于 `u64::saturating_sub_signed`。
///
/// # 示例
///
/// ```
/// assert_eq!(saturating_sub_u64(1, 2), 0);
/// assert_eq!(saturating_sub_u64(1, -2), 3);
/// assert_eq!(saturating_sub_u64(u64::MAX - 2, -3), u64::MAX);
/// ```
pub const fn saturating_sub_u64(a: u64, b: i64) -> u64 {
    let d = diff_u64_i64(a, b);
    if d < 0 {
        0
    } else if d > u64::MAX as i128 {
        u64::MAX
    } else {
        d as u64
    }
}

/// 计算 `a - b`，按 2^64 回绕。等价于 `u64::wrapping_sub_signed`。
///
/// # 示例
///
/// ```
/// assert_eq!(wrapping_sub_u64(1, 2), u64::MAX);
/// assert_eq!(wrapping_sub_u64(1, -2), 3);
/// ```
pub const fn wrapping_sub_u64(a: u64, b: i64) -> u64 {
    wrap_u64(diff_u64_i64(a, b))
}

/// 计算 `a - b`，返回 `(结果, 是否发生算术溢出)`；溢出时结果按 2^64 回绕。
/// 等价于 `u64::overflowing_sub_signed`。
///
/// # 示例
///
/// ```
/// assert_eq!(overflowing_sub_u64(1, 2), (u64::MAX, true));
/// assert_eq!(overflowing_sub_u64(1, -2), (3, false));
/// ```
pub const fn overflowing_sub_u64(a: u64, b: i64) -> (u64, bool) {
    let d = diff_u64_i64(a, b);
    (wrap_u64(d), !fits_u64(d))
}

/// 计算 `a - b`（两者
