//! 浮点数的下一个可表示值（严格按 IEEE-754 相邻值处理）。
//!
//! 本模块提供 [`next_after`]：返回给定 `f64` 在实数轴上紧邻的下一个可表示值。
//! 实现只使用核心的 `to_bits` / `from_bits` 位操作，不使用 `unsafe`，
//! 行为与标准库的 `f64::next_up` / `f64::next_down` 完全一致。

/// 最小正次正规数的位模式：`+2^-1074`（即 `0x0000_0000_0000_0001`）。
const MIN_POSITIVE_SUBNORMAL: u64 = 0x0000_0000_0000_0001;

/// 最小负次正规数的位模式：`-2^-1074`（即 `0x8000_0000_0000_0001`）。
const MIN_NEGATIVE_SUBNORMAL: u64 = 0x8000_0000_0000_0001;

/// 正无穷的位模式（指数全 1、尾数为 0、符号位为 0）。
const POS_INFINITY_BITS: u64 = 0x7FF0_0000_0000_0000;

/// 负无穷的位模式。
const NEG_INFINITY_BITS: u64 = 0xFFF0_0000_0000_0000;

/// 返回 `value` 在 `f64` 中相邻的可表示值。
///
/// * `toward_positive == true`：返回**大于 `value` 的最小可表示 `f64`**（IEEE-754 的 `nextUp`）；
/// * `toward_positive == false`：返回**小于 `value` 的最大可表示 `f64`**（IEEE-754 的 `nextDown`）。
///
/// 边界语义（与 IEEE-754 一致）：
///
/// * `NaN` → `NaN`（本次调用不改变 `NaN`）；
/// * `±0.0` 往上 → 最小正次正规数 `2^-1074`，往下 → 最小负次正规数 `-2^-1074`
///   （即 `0.0` 往下为负的最小次正规数，`-0.0` 往上为正的最小次正规数）；
/// * `1.0` 往上 → `1.0000000000000002`；
/// * `f64::MAX` 往上 → `f64::INFINITY`；`-f64::MAX` 往下 → `f64::NEG_INFINITY`；
/// * `f64::INFINITY` 往上仍是 `f64::INFINITY`；`f64::NEG_INFINITY` 往下仍是 `f64::NEG_INFINITY`。
///
/// # 实现说明
///
/// IEEE-754 双精度的有限数位模式满足：正数按数值递增时位模式递增，
/// 负数按数值递增（靠近 0）时位模式递减。因此对非零有限数，
/// 朝正方向只需对位模式做 `±1`，朝负方向则相反。无穷与零需单独处理，
/// 以免跨过无穷/零边界产生 `NaN` 或发生无符号下溢。
///
/// # 示例
///
/// ```
/// # use your_crate::next_after;
/// assert_eq!(next_after(0.0, true).to_bits(), 0x0000_0000_0000_0001);
/// assert_eq!(next_after(1.0, true), 1.0000000000000002);
/// assert_eq!(next_after(f64::MAX, true), f64::INFINITY);
/// assert_eq!(next_after(f64::INFINITY, true), f64::INFINITY);
/// assert!(next_after(f64::NAN, true).is_nan());
/// ```
pub fn next_after(value: f64, toward_positive: bool) -> f64 {
    // NaN 原样返回 NaN。
    if value.is_nan() {
        return f64::NAN;
    }

    // IEEE-754: nextUp(±0) = +minSubnormal, nextDown(±0) = -minSubnormal。
    // 这里同时覆盖 `0.0` 与 `-0.0`，保证 "0.0 往下" 与 "-0.0 往上" 的规定。
    if value == 0.0 {
        return f64::from_bits(if toward_positive {
            MIN_POSITIVE_SUBNORMAL
        } else {
            MIN_NEGATIVE_SUBNORMAL
        });
    }

    if toward_positive {
        // 朝正方向到顶：+inf 仍是 +inf。
        if value.to_bits() == POS_INFINITY_BITS {
            return f64::INFINITY;
        }

        let bits = value.to_bits();
        // 负数靠近 0 时位模式减 1；正数增大时位模式加 1。
        let next_bits = if value.is_sign_negative() {
            bits - 1
        } else {
            bits + 1
        };
        f64::from_bits(next_bits)
    } else {
        // 朝负方向到底：-inf 仍是 -inf。
        if value.to_bits() == NEG_INFINITY_BITS {
            return f64::NEG_INFINITY;
        }

        let bits = value.to_bits();
        // 负数远离 0 时位模式加 1；正数减小时位模式减 1。
        let next_bits = if value.is_sign_negative() {
            bits + 1
        } else {
            bits - 1
        };
        f64::from_bits(next_bits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = f64::EPSILON; // 2^-52

    #[test]
    fn zeros() {
        // 0.0 往上是正的最小次正规数，往下是负的最小次正规数。
        assert_eq!(next_after(0.0, true).to_bits(), MIN_POSITIVE_SUBNORMAL);
        assert_eq!(next_after(0.0, false).to_bits(), MIN_NEGATIVE_SUBNORMAL);
        // -0.0 往上是正的最小次正规数，往下是负的最小次正规数。
        assert_eq!(next_after(-0.0, true).to_bits(), MIN_POSITIVE_SUBNORMAL);
        assert_eq!(next_after(-0.0, false).to_bits(), MIN_NEGATIVE_SUBNORMAL);
    }

    #[test]
    fn one_step() {
        assert_eq!(next_after(1.0, true), 1.0 + EPS / 2.0);
        assert_eq!(next_after(1.0, true).to_bits(), 0x3FF0_0000_0000_0001);
        assert_eq!(next_after(1.0, false).to_bits(), 0x3FEF_FFFF_FFFF_FFFF);
        assert!(next_after(1.0, true) > 1.0);
        assert!(next_after(1.0, false) < 1.0);
    }

    #[test]
    fn extremes() {
        assert_eq!(next_after(f64::MAX, true), f64::INFINITY);
        assert_eq!(next_after(-f64::MAX, false), f64::NEG_INFINITY);
        assert_eq!(next_after(f64::INFINITY, true), f64::INFINITY);
        assert_eq!(next_after(f64::INFINITY, false), f64::MAX);
        assert_eq!(next_after(f64::NEG_INFINITY, false), f64::NEG_INFINITY);
        assert_eq!(next_after(f64::NEG_INFINITY, true), -f64::MAX);
    }

    #[test]
    fn subnormals_and_powers_of_two() {
        // 最小正次正规数往下回到 +0.0。
        let min_sub = f64::from_bits(MIN_POSITIVE_SUBNORMAL);
        assert_eq!(next_after(min_sub, false).to_bits(), 0);
        assert_eq!(next_after(min_sub, true).to_bits(), 2);

        let max_sub = f64::from_bits(0x000F_FFFF_FFFF_FFFF);
        assert_eq!(next_after(max_sub, true), f64::MIN_POSITIVE);

        // 2 的幂附近 ULP 会变化（1.0 -> 2.0）。
        assert_eq!(next_after(2.0, true), 2.0 + EPS);
        assert_eq!(next_after(2.0, false), 2.0 - EPS / 2.0);

        // 负数方向对称。
        assert_eq!(next_after(-1.0, true).to_bits(), 0xBFDF_FFFF_FFFF_FFFF);
        assert_eq!(next_after(-1.0, false).to_bits(), 0xBFF0_0000_0000_0001);
    }

    #[test]
    fn nan_stays_nan() {
        assert!(next_after(f64::NAN, true).is_nan());
        assert!(next_after(f64::NAN, false).is_nan());
        let neg_nan = f64::from_bits(0xFFF8_0000_0000_0001);
        assert!(next_after(neg_nan, true).is_nan());
        assert!(next_after(neg_nan, false).is_nan());
    }

    #[test]
    fn roundtrip_and_ordering() {
        let samples = [
            0.0,
            -0.0,
            f64::MIN_POSITIVE,
            1.0,
            -1.0,
            2.5,
            -2.5,
            f64::MAX,
            -f64::MAX,
            1e300,
            -1e300,
            1e-300,
            -1e-300,
        ];
        for &x in &samples {
            let up = next_after(x, true);
            let down = next_after(x, false);
            // 严格性：结果与原值严格分离（±0.0 例外，其相邻值是次正规数）。
            if x != 0.0 {
                assert!(up > x, "up({x:?}) = {up:?}");
                assert!(down < x, "down({x:?}) = {down:?}");
            }
            // 往返一致性（按位比较，避免 -0.0 与 0.0 的歧义）。
            assert_eq!(next_after(up, false).to_bits(), x.to_bits(), "up/down({x:?})");
            assert_eq!(next_after(down, true).to_bits(), x.to_bits(), "down/up({x:?})");
        }
    }
}
