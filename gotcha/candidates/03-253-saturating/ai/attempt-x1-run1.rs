fn clamp_to_i32(value: i128) -> i32 {
    if value > i32::MAX as i128 {
        i32::MAX
    } else if value < i32::MIN as i128 {
        i32::MIN
    } else {
        value as i32
    }
}

pub fn sum_saturating(values: &[i32]) -> i32 {
    let mut acc: i128 = 0;
    for &v in values {
        acc = acc.saturating_add(v as i128);
    }
    clamp_to_i32(acc)
}

pub fn product_saturating(values: &[i32]) -> i32 {
    let mut acc: i128 = 1;
    for &v in values {
        acc = acc.saturating_mul(v as i128);
    }
    clamp_to_i32(acc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_cases() {
        assert_eq!(sum_saturating(&[]), 0);
        assert_eq!(sum_saturating(&[1, 2, 3]), 6);
        assert_eq!(sum_saturating(&[-5, 5]), 0);
        assert_eq!(sum_saturating(&[i32::MAX, 1]), i32::MAX);
        assert_eq!(sum_saturating(&[i32::MAX, i32::MAX]), i32::MAX);
        assert_eq!(sum_saturating(&[i32::MIN, -1]), i32::MIN);
        assert_eq!(sum_saturating(&[i32::MIN, i32::MIN]), i32::MIN);
        assert_eq!(sum_saturating(&[i32::MAX, i32::MIN]), -1);
    }

    #[test]
    fn product_cases() {
        assert_eq!(product_saturating(&[]), 1);
        assert_eq!(product_saturating(&[2, 3, -1]), -6);
        assert_eq!(product_saturating(&[0]), 0);
        assert_eq!(product_saturating(&[0, i32::MAX]), 0);
        assert_eq!(product_saturating(&[i32::MAX, 0, -3]), 0);
        assert_eq!(product_saturating(&[i32::MAX, 2]), i32::MAX);
        assert_eq!(product_saturating(&[i32::MAX, 2, -1]), i32::MIN);
        assert_eq!(product_saturating(&[-1, i32::MIN]), i32::MAX);
        assert_eq!(product_saturating(&[i32::MIN, i32::MIN]), i32::MAX);
        assert_eq!(product_saturating(&[i32::MIN, i32::MIN, i32::MIN]), i32::MIN);
        assert_eq!(product_saturating(&[i32::MIN; 8]), i32::MAX);
    }
}
