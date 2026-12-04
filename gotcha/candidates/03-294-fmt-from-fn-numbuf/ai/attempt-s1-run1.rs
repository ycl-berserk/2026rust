//! 零分配格式化工具：
//!
//! * [`make_display`] 把闭包包装成 [`FromFn`]（同时实现 `Display` 与 `Debug`）。
//! * [`format_i128`] 把十进制整数写进栈上的 [`NumBuffer`]，完全不碰堆。

use core::fmt::NumBuffer;
use std::fmt::{self, Formatter, FromFn, Write};

/// 把 `f` 包装为 [`FromFn<F>`]。
///
/// 只要 `F: Fn(&mut Formatter<'_>) -> fmt::Result`，返回值就同时实现了
/// `Display` 与 `Debug`，可直接用于 `{}`、`{:?}`、`format!`、`write!`，
/// 也可嵌进更大的格式化字符串中，全程零堆分配。
#[inline]
pub fn make_display<F>(f: F) -> FromFn<F>
where
    F: Fn(&mut Formatter<'_>) -> fmt::Result,
{
    FromFn::new(f)
}

/// 将 `n` 以十进制写入栈缓冲区 `buf`（零堆分配），返回借用 `buf` 的结果切片。
///
/// 正确处理 `0`、负数、`i128::MIN` 与 `i128::MAX`。
pub fn format_i128<'a>(n: i128, buf: &'a mut NumBuffer<i128>) -> &'a str {
    // 先清空，保证返回的切片里只有本次的数字。
    buf.clear();

    // `i128::MIN` 没有对应的正数（取反会溢出），因此模长按 `u128` 处理：
    // `unsigned_abs` 对每个 `i128` 都安全，含 `i128::MIN`（2^127 落在 `u128` 内）。
    let negative = n < 0;
    let mut magnitude: u128 = n.unsigned_abs();

    // `u128::MAX` = 340282366920938463463374607431768211455 共 39 位，
    // 再留 1 字节放负号。
    let mut digits = [0u8; 40];
    let mut len = 0usize;

    if magnitude == 0 {
        digits[len] = b'0';
        len += 1;
    } else {
        while magnitude != 0 {
            digits[len] = b'0' + (magnitude % 10) as u8;
            magnitude /= 10;
            len += 1;
        }
    }

    if negative {
        digits[len] = b'-';
        len += 1;
    }

    // 先按逆序填的，这里翻转成正常顺序。
    digits[..len].reverse();

    // 写入的字节全是 ASCII，UTF-8 校验必然成功。
    let text = core::str::from_utf8(&digits[..len]).expect("digits are ASCII");

    // `NumBuffer<T>` 是固定大小、栈存储的 `fmt::Write` 接收端；
    // 任意 `i128`（39 位 + 符号）都装得下，因此写入不会失败。
    buf.write_str(text).expect("NumBuffer<i128> holds any i128");

    // `buf` 之后不再使用，重借用可延伸到 `'a`。
    buf.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    #[test]
    fn formats_boundary_values() {
        let mut b = NumBuffer::<i128>::new();
        assert_eq!(format_i128(0, &mut b), "0");
        assert_eq!(format_i128(-1, &mut b), "-1");
        assert_eq!(format_i128(12345, &mut b), "12345");
        assert_eq!(
            format_i128(i128::MIN, &mut b),
            "-170141183460469231731687303715884105728"
        );
        assert_eq!(
            format_i128(i128::MAX, &mut b),
            "340282366920938463463374607431768211455"
        );
    }

    #[test]
    fn from_fn_is_display_and_debug() {
        let d = make_display(|f| f.write_str("hello"));
        assert_eq!(format!("{d}"), "hello");
        assert_eq!(format!("{d:?}"), "hello");
    }
}
