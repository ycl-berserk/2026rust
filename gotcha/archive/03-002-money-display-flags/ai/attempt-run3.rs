//! 以“分”为单位的金额类型，手写 `Display`。
//!
//! 格式化规则：
//! * 显示成 `元.两位小数`，如 `123` → `1.23`、`-5` → `-0.05`；
//! * 支持 `Formatter` 的 width / fill / align（语义与 `Formatter::pad` 一致，默认右对齐）；
//! * 支持 `sign_plus`：非负数前加 `+`，负数仍为 `-`；
//! * `i64::MIN` 也必须能正常显示（绝对值不溢出）。

use std::fmt;
use std::str;

/// 以“分”为单位的金额。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Money {
    cents: i64,
}

impl Money {
    /// 以“分”为单位创建金额。
    #[inline]
    pub fn new(cents: i64) -> Money {
        Money { cents }
    }

    /// 返回金额的“分”表示。
    #[inline]
    pub fn cents(&self) -> i64 {
        self.cents
    }
}

impl From<i64> for Money {
    #[inline]
    fn from(cents: i64) -> Money {
        Money::new(cents)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `i64::MIN` 不能直接 `abs()`（会溢出），
        // 先转成 i128 中转，再取无符号绝对值，保证永不溢出。
        let negative = self.cents < 0;
        let magnitude = (self.cents as i128).unsigned_abs(); // u128
        let yuan = magnitude / 100;
        let frac = magnitude % 100;

        // 符号：负数固定 '-'；非负数仅在 sign_plus 时加 '+'。
        let sign = if negative {
            Some(b'-')
        } else if f.sign_plus() {
            Some(b'+')
        } else {
            None
        };

        // 手写十进制转换，写入栈上的缓冲区，避免分配：
        // 最长为 符号 1 + 18 位整数 + '.' 1 + 2 位小数 = 22 字节。
        let mut buf = [0u8; 32];
        let mut end = buf.len();

        // 两位小数（先写低位）
        end -= 1;
        buf[end] = b'0' + (frac % 10) as u8;
        end -= 1;
        buf[end] = b'0' + (frac / 10) as u8;

        // 小数点
        end -= 1;
        buf[end] = b'.';

        // 整数部分：至少一位 0
        if yuan == 0 {
            end -= 1;
            buf[end] = b'0';
        } else {
            let mut y = yuan;
            while y > 0 {
                end -= 1;
                buf[end] = b'0' + (y % 10) as u8;
                y /= 10;
            }
        }

        // 符号
        if let Some(s) = sign {
            end -= 1;
            buf[end] = s;
        }

        // 缓冲区内容全部是 ASCII，转换不可能失败；但仍避免 panic。
        let s = str::from_utf8(&buf[end..]).map_err(|_| fmt::Error)?;

        // 交给 Formatter::pad 处理 width / fill / align（默认右对齐）。
        f.pad(s)
    }
}

#[cfg(test)]
mod tests {
    use super::Money;

    #[test]
    fn basic() {
        assert_eq!(Money::new(123).to_string(), "1.23");
        assert_eq!(Money::new(5).to_string(), "0.05");
        assert_eq!(Money::new(100).to_string(), "1.00");
        assert_eq!(Money::new(0).to_string(), "0.00");
        assert_eq!(Money::new(-5).to_string(), "-0.05");
        assert_eq!(Money::new(-123).to_string(), "-1.23");
    }

    #[test]
    fn extremes() {
        assert_eq!(Money::new(i64::MAX).to_string(), "92233720368547758.07");
        assert_eq!(Money::new(i64::MIN).to_string(), "-92233720368547758.08");
    }

    #[test]
    fn padding() {
        assert_eq!(format!("{:>8}", Money::new(123)), "    1.23");
        assert_eq!(format!("{:<8}", Money::new(123)), "1.23    ");
        assert_eq!(format!("{:^8}", Money::new(123)), "  1.23  ");
        assert_eq!(format!("{:*>8}", Money::new(123)), "****1.23");
        assert_eq!(format!("{:*<8}", Money::new(123)), "1.23****");
    }

    #[test]
    fn sign_plus() {
        assert_eq!(format!("{:+}", Money::new(123)), "+1.23");
        assert_eq!(format!("{:+}", Money::new(-123)), "-1.23");
        assert_eq!(format!("{:+}", Money::new(0)), "+0.00");
        assert_eq!(format!("{:>+8}", Money::new(123)), "   +1.23");
    }

    #[test]
    fn accessors() {
        assert_eq!(Money::new(123).cents(), 123);
        assert_eq!(Money::new(i64::MIN).cents(), i64::MIN);
    }
}
