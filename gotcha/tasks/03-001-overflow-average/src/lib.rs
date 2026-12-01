//! 安全的整数平均值。

/// 返回切片的算术平均值（向零截断）；空切片返回 `None`。
///
/// 求和时先提升到 `i64`，因此 `i32::MAX` / `i32::MIN` 这类边界值不会溢出。
pub fn average(values: &[i32]) -> Option<i32> {
    if values.is_empty() {
        return None;
    }
    let sum: i64 = values.iter().map(|&v| i64::from(v)).sum();
    Some((sum / values.len() as i64) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_is_none() {
        assert_eq!(average(&[]), None);
    }

    #[test]
    fn truncates_toward_zero() {
        assert_eq!(average(&[1, 2]), Some(1));
        assert_eq!(average(&[-1, -2]), Some(-1));
    }

    #[test]
    fn extremes_do_not_overflow() {
        assert_eq!(average(&[i32::MAX, i32::MAX]), Some(i32::MAX));
        assert_eq!(average(&[i32::MIN, i32::MIN]), Some(i32::MIN));
    }
}
