//! 1.90 的混合符号减法 + 1.91 的 `checked_signed_diff`。

pub const fn checked_sub_u64(a: u64, b: i64) -> Option<u64> {
    a.checked_sub_signed(b)
}

pub const fn saturating_sub_u64(a: u64, b: i64) -> u64 {
    a.saturating_sub_signed(b)
}

pub const fn wrapping_sub_u64(a: u64, b: i64) -> u64 {
    a.wrapping_sub_signed(b)
}

pub const fn overflowing_sub_u64(a: u64, b: i64) -> (u64, bool) {
    a.overflowing_sub_signed(b)
}

pub const fn checked_signed_diff_u64(a: u64, b: u64) -> Option<i64> {
    a.checked_signed_diff(b)
}
