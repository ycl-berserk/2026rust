pub fn sum_saturating(values: &[i32]) -> i32 {
    values.iter().copied().fold(0, i32::saturating_add)
}

pub fn product_saturating(values: &[i32]) -> i32 {
    values.iter().copied().fold(1, i32::saturating_mul)
}
