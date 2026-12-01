//! 中位数：空切片与 NaN 都通过 `Err` 报告，不 panic。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatsError {
    Empty,
    NotANumber,
}

/// 原地排序后返回中位数。
pub fn median(values: &mut [f64]) -> Result<f64, StatsError> {
    if values.is_empty() {
        return Err(StatsError::Empty);
    }
    if values.iter().any(|value| value.is_nan()) {
        return Err(StatsError::NotANumber);
    }

    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        Ok(values[middle])
    } else {
        Ok((values[middle - 1] + values[middle]) / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_and_even() {
        assert_eq!(median(&mut [3.0, 1.0, 2.0]), Ok(2.0));
        assert_eq!(median(&mut [4.0, 1.0, 3.0, 2.0]), Ok(2.5));
    }

    #[test]
    fn rejects_nan() {
        assert_eq!(median(&mut [1.0, f64::NAN]), Err(StatsError::NotANumber));
        assert_eq!(median(&mut []), Err(StatsError::Empty));
    }
}
