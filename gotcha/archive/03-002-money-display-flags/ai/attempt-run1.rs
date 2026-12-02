//! 以“分”为单位的金额类型 `Money`，并手写 `Display` 实现。
//!
//! 输出形如 `元.两位小数`，并完整支持 `Formatter` 的 width / fill / align
//! 以及 `sign_plus` 标志；全程只使用标准库，不使用 `unsafe`。

use std::fmt;

/// 以“分”为最小单位表示的金额（可为负）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Money {
    /// 以“分”为单位的金额数值。
    cents: i64,
}

impl Money {
    /// 用“分”为单位的数值创建金额。
    pub fn new(cents: i64) -> Money {
        Money { cents }
    }

    /// 返回以“分”为单位的原始数值。
    pub fn cents(&self) -> i64 {
        self.cents
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // 负号由 `pad_integral` 统一负责，这里只处理绝对值，
        // 使用 wrapping_abs + 无符号转换，保证 i64::MIN 不会溢出。
        let is_nonneg = self.cents >= 0;
        let abs = self.cents.wrapping_abs() as u64;

        let yuan = abs / 100;
        let cents = abs % 100;

        // 纯数字部分（不含符号），例如 "1.23"、"0.05"、"92233720368547758.08"
        let buf = format!("{}.{:02}", yuan, cents);

        // `pad_integral` 会：
        //   * 根据 `sign_plus()` 决定是否输出 '+'，负数照常输出 '-'；
        //   * 处理 width / fill / align（默认右对齐），语义与标准库数字格式化一致。
        f.pad_integral(is_nonneg, "", buf.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_formatting() {
        assert_eq!(Money::new(123).to_string(), "1.23");
        assert_eq!(Money::new(5).to_string(), "0.05");
        assert_eq!(Money::new(100).to_string(), "1.00");
        assert_eq!(Money::new(0).to_string(), "0.00");
        assert_eq!(Money::new(-5).to_string(), "-0.05");
        assert_eq!(Money::new(-123).to_string(), "-1.23");
    }

    #[test]
    fn i64_min_does_not_overflow() {
        assert_eq!(Money::new(i64::MIN).to_string(), "-92233720368547758.08");
        assert_eq!(Money::new(i64::MAX).to_string(), "92233720368547758.07");
    }

    #[test]
    fn width_fill_align() {
        assert_eq!(format!("{:>8}", Money::new(123)), "    1.23");
        assert_eq!(format!("{:<8}", Money::new(123)), "1.23    ");
        assert_eq!(format!("{:^8}", Money::new(123)), "  1.23  ");
        assert_eq!(format!("{:*>8}", Money::new(123)), "****1.23");
        assert_eq!(format!("{:*<8}", Money::new(123)), "1.23****");
        assert_eq!(format!("{:*^8}", Money::new(123)), "**1.23**");
        // 默认右对齐
        assert_eq!(format!("{:8}", Money::new(123)), "    1.23");
        assert_eq!(format!("{:08}", Money::new(123)), "00001.23");
    }

    #[test]
    fn sign_plus_flag() {
        assert_eq!(format!("{:+}", Money::new(123)), "+1.23");
        assert_eq!(format!("{:+}", Money::new(-123)), "-1.23");
        assert_eq!(format!("{:+>8}", Money::new(123)), "   +1.23");
    }

    #[test]
    fn accessors() {
        let m = Money::new(-7);
        assert_eq!(m.cents(), -7);
    }
}
