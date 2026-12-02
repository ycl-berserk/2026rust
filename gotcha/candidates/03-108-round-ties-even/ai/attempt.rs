//! 四舍六入五成双（round half to even，亦称“银行家舍入”）。
//!
//! 实现严格等价于 IEEE 754-2019 的 `roundToIntegralTiesToEven`：
//! 只使用标准库，不使用 `unsafe`，O(1) 时间、O(1) 空间。

/// 按“四舍六入五成双”规则把 `value` 取整为最接近的整数（以 `f64` 返回）。
///
/// # 规则
///
/// * 非一半（非 `.5`）的值按最近整数取整：
///   `2.4 -> 2.0`，`2.6 -> 3.0`，`-0.6 -> -1.0`
/// * 恰好为一半（`.5`）时取最接近的**偶数**整数：
///   `0.5 -> 0.0`，`1.5 -> 2.0`，`2.5 -> 2.0`，`3.5 -> 4.0`，
///   `-0.5 -> -0.0`，`-1.5 -> -2.0`，`-2.5 -> -2.0`
/// * `NaN` 原样返回（保留 payload）；
/// * `±INFINITY` 原样返回；
/// * `-0.0`（以及取整结果为零时的负号）保留负号。
///
/// # 示例
///
/// ```
/// use your_crate::round_even; // 视包名而定
/// assert_eq!(round_even(2.5), 2.0);
/// assert_eq!(round_even(3.5), 4.0);
/// assert_eq!(round_even(2.4), 2.0);
/// assert_eq!(round_even(2.6), 3.0);
/// assert_eq!(round_even(-1.5), -2.0);
/// assert!(round_even(-0.5).is_sign_negative());
/// ```
pub fn round_even(value: f64) -> f64 {
    // NaN 与 ±∞：原样返回（NaN 保留其位模式）。
    if !value.is_finite() {
        return value;
    }

    // trunc 保留零的符号：trunc(-0.5) == -0.0，trunc(-0.3) == -0.0。
    let t = value.trunc();
    // |d| < 1.0，且该减法是精确的（结果可表示，故无舍入误差）。
    let d = value - t;
    let ad = d.abs();

    if ad < 0.5 {
        // 最近整数就是 t；若 t 为零，其负号得以保留。
        return t;
    }

    if ad > 0.5 {
        // 跨过 .5，向远离零的方向进一位。
        return if d > 0.0 { t + 1.0 } else { t - 1.0 };
    }

    // 恰好 .5：在 t 与 t ± 1 中取偶数者（两者奇偶性必相反）。
    // 注意 t = -0.0 时 -0.0 % 2.0 == 0.0 成立，故返回 -0.0，符合要求。
    if t % 2.0 == 0.0 {
        t
    } else if d > 0.0 {
        t + 1.0
    } else {
        t - 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::round_even;

    #[test]
    fn half_cases_positive() {
        assert_eq!(round_even(0.5), 0.0);
        assert_eq!(round_even(1.5), 2.0);
        assert_eq!(round_even(2.5), 2.0);
        assert_eq!(round_even(3.5), 4.0);
        assert_eq!(round_even(4.5), 4.0);
        assert_eq!(round_even(5.5), 6.0);
    }

    #[test]
    fn half_cases_negative_keep_sign_of_zero() {
        let r = round_even(-0.5);
        assert_eq!(r, 0.0);
        assert!(r.is_sign_negative(), "-0.5 应得到 -0.0");
        assert_eq!(round_even(-1.5), -2.0);
        assert_eq!(round_even(-2.5), -2.0);
        assert_eq!(round_even(-3.5), -4.0);
        assert_eq!(round_even(-4.5), -4.0);
    }

    #[test]
    fn ordinary_rounding() {
        assert_eq!(round_even(2.4), 2.0);
        assert_eq!(round_even(2.6), 3.0);
        assert_eq!(round_even(-2.4), -2.0);
        assert_eq!(round_even(-2.6), -3.0);
        assert_eq!(round_even(0.4), 0.0);
        assert_eq!(round_even(0.6), 1.0);
    }

    #[test]
    fn specials() {
        assert!(round_even(f64::NAN).is_nan());
        assert_eq!(round_even(f64::INFINITY), f64::INFINITY);
        assert_eq!(round_even(f64::NEG_INFINITY), f64::NEG_INFINITY);
        assert_eq!(round_even(-0.0).to_bits(), (-0.0f64).to_bits());
        assert_eq!(round_even(0.0).to_bits(), 0.0f64.to_bits());
        assert_eq!(round_even(f64::MAX), f64::MAX);
        assert_eq!(round_even(f64::MIN), f64::MIN);
    }

    #[test]
    fn agrees_with_std_round_ties_even_bitwise() {
        // 与标准库的 round_ties_even（IEEE roundTiesToEven）逐位一致。
        let mut v = -1024.0f64;
        let mut i = 0u64;
        while v <= 1024.0 {
            assert_eq!(round_even(v).to_bits(), v.round_ties_even().to_bits(), "v = {v}");
            // 再覆盖若干“恰好一半”附近值
            for k in -8..=8i64 {
                let x = (k as f64) * 0.5 + v;
                assert_eq!(
                    round_even(x).to_bits(),
                    x.round_ties_even().to_bits(),
                    "x = {x}"
                );
            }
            i += 1;
            v = -1024.0 + (i as f64) * 0.25;
        }
    }
}
