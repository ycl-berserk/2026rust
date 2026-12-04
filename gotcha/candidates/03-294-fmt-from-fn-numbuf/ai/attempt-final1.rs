//! 零分配格式化：`FromFn` 闭包包装 + `NumBuffer<i128>` 栈缓冲区整数格式化。
//!
//! 仅使用标准库，不使用 `unsafe`；整数格式化全程在栈缓冲区上完成，不发生任何堆分配。

use core::fmt::NumBuffer;
use std::fmt::{self, Formatter, FromFn};

/// `i128` 十进制表示所需的最大字节数：1 字节符号 + 最多 39 位数字。
const MAX_I128_DEC_LEN: usize = 40;

/// 把闭包 `f` 包装成同时实现 [`fmt::Display`] 与 [`fmt::Debug`] 的 [`FromFn`]。
///
/// 之后即可用 `to_string()` / `format!("{:?}", ...)` 直接得到闭包写入的内容。
pub fn make_display<F>(f: F) -> FromFn<F>
where
    F: Fn(&mut Formatter<'_>) -> fmt::Result,
{
    FromFn::new(f)
}

/// 把 `n` 的十进制表示零堆分配地写入栈缓冲区 `buf`，返回其中的字符串切片。
///
/// 覆盖 `0`、负数、`i128::MIN`（`-170141183460469231731687303715884105728`，40 字节）
/// 与 `i128::MAX`（39 字节）。
pub fn format_i128<'a>(n: i128, buf: &'a mut NumBuffer<i128>) -> &'a str {
    // NumBuffer<T> 暴露其内部栈字节区，容量按 T 的十进制最大长度（含符号）分配。
    let bytes: &'a mut [u8] = buf.as_mut_slice();
    debug_assert!(
        bytes.len() >= MAX_I128_DEC_LEN,
        "NumBuffer<i128> 容量不足以容纳 i128 的十进制表示"
    );

    let negative = n < 0;
    // `unsigned_abs()` 对 `i128::MIN` 返回 2^127：不溢出，也无需取负。
    let mut mag = n.unsigned_abs();

    // 计算十进制位数（0 算 1 位）。
    let mut digits = 1usize;
    let mut t = mag;
    while t >= 10 {
        t /= 10;
        digits += 1;
    }

    let start = if negative { 1 } else { 0 };
    let len = start + digits;
    debug_assert!(bytes.len() >= len);

    // 从低位往高位写入数字，正好填满 [start, len)。
    let mut i = len;
    while i > start {
        i -= 1;
        bytes[i] = b'0' + (mag % 10) as u8;
        mag /= 10;
    }
    if negative {
        bytes[0] = b'-';
    }

    // 写入的只有 ASCII 数字和可选的 '-'，UTF-8 校验必然通过。
    match core::str::from_utf8(&bytes[..len]) {
        Ok(s) => s,
        Err(_) => unreachable!("写入的字节均为 ASCII，必然合法 UTF-8"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn make_display_is_display_and_debug() {
        let d = make_display(|f: &mut Formatter<'_>| write!(f, "n={}", 7));
        assert_eq!(d.to_string(), "n=7");
        assert_eq!(format!("{d:?}"), "n=7");
    }

    #[test]
    fn format_i128_cases() {
        let cases: [(i128, &str); 7] = [
            (0, "0"),
            (1, "1"),
            (-1, "-1"),
            (42, "42"),
            (-42, "-42"),
            (i128::MAX, "170141183460469231731687303715884105727"),
            (i128::MIN, "-170141183460469231731687303715884105728"),
        ];
        for (n, expected) in cases {
            let mut buf = NumBuffer::new();
            assert_eq!(format_i128(n, &mut buf), expected, "n = {n}");
        }
    }
}
