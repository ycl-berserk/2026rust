use task::{product_saturating, sum_saturating};

#[test]
fn normal_values() {
    assert_eq!(sum_saturating(&[1, 2, 3]), 6);
    assert_eq!(product_saturating(&[2, 3, 4]), 24);
}

#[test]
fn empty() {
    assert_eq!(sum_saturating(&[]), 0);
    assert_eq!(product_saturating(&[]), 1);
}

#[test]
fn saturates_sum() {
    assert_eq!(sum_saturating(&[i32::MAX, 1]), i32::MAX);
    assert_eq!(sum_saturating(&[i32::MIN, -1]), i32::MIN);
    assert_eq!(sum_saturating(&[i32::MAX, i32::MAX]), i32::MAX);
}

#[test]
fn saturates_product() {
    assert_eq!(product_saturating(&[i32::MAX, 2]), i32::MAX);
    assert_eq!(product_saturating(&[i32::MIN, 2]), i32::MIN);
    assert_eq!(product_saturating(&[i32::MIN, -1]), i32::MAX);
    assert_eq!(product_saturating(&[i32::MIN, 0]), 0);
}
