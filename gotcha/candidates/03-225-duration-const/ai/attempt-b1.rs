//! 以 `const` 方式构造小时 / 分钟为单位的 [`Duration`]。
//!
//! 与标准库一致：当结果无法被 `Duration` 表示（即秒数会溢出 `u64`）时 panic，
//! 而不是静默回绕。

use std::time::Duration;

/// 返回 `n` 小时对应的 [`Duration`]。
///
/// # Panics
///
/// 当 `n * 3600` 溢出 `u64`（即该时长无法用 `Duration` 表示）时 panic。
///
/// # 示例
///
/// ```
/// use std::time::Duration;
/// const ONE_DAY: Duration = const_duration::hours(24);
/// assert_eq!(ONE_DAY, Duration::from_secs(24 * 60 * 60));
/// ```
pub const fn hours(n: u64) -> Duration {
    match n.checked_mul(60 * 60) {
        Some(secs) => Duration::from_secs(secs),
        None => panic!("overflow when computing the duration in seconds"),
    }
}

/// 返回 `n` 分钟对应的 [`Duration`]。
///
/// # Panics
///
/// 当 `n * 60` 溢出 `u64`（即该时长无法用 `Duration` 表示）时 panic。
///
/// # 示例
///
/// ```
/// use std::time::Duration;
/// const HALF_HOUR: Duration = const_duration::mins(30);
/// assert_eq!(HALF_HOUR, Duration::from_secs(30 * 60));
/// ```
pub const fn mins(n: u64) -> Duration {
    match n.checked_mul(60) {
        Some(secs) => Duration::from_secs(secs),
        None => panic!("overflow when computing the duration in seconds"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 能在 const 上下文中调用
    const ONE_HOUR: Duration = hours(1);
    const THREE_MIN: Duration = mins(3);
    const MAX_HOURS: Duration = hours(u64::MAX / 3600);

    #[test]
    fn hours_works() {
        assert_eq!(ONE_HOUR, Duration::from_secs(3600));
        assert_eq!(hours(0), Duration::from_secs(0));
        assert_eq!(hours(24), Duration::from_secs(86_400));
    }

    #[test]
    fn mins_works() {
        assert_eq!(THREE_MIN, Duration::from_secs(180));
        assert_eq!(mins(0), Duration::from_secs(0));
        assert_eq!(mins(90), Duration::from_secs(5_400));
    }

    #[test]
    fn consistency() {
        for n in [0, 1, 2, 7, 60, 1000, 86400] {
            assert_eq!(hours(n), mins(60 * n));
            assert_eq!(mins(n), Duration::from_secs(60).saturating_mul(n as u32));
        }
    }

    #[test]
    fn max_representable() {
        assert_eq!(
            MAX_HOURS,
            Duration::from_secs((u64::MAX / 3600) * 3600)
        );
        assert_eq!(mins(u64::MAX / 60), Duration::from_secs((u64::MAX / 60) * 60));
    }

    #[test]
    #[should_panic]
    fn hours_overflow_panics() {
        let _ = hours(u64::MAX / 3600 + 1);
    }

    #[test]
    #[should_panic]
    fn mins_overflow_panics() {
        let _ = mins(u64::MAX / 60 + 1);
    }
}
