use task::{
    checked_signed_diff_u64, checked_sub_u64, overflowing_sub_u64, saturating_sub_u64,
    wrapping_sub_u64,
};

const C1: Option<u64> = checked_sub_u64(1, -2);
const C2: u64 = saturating_sub_u64(0, 1);
const C3: u64 = wrapping_sub_u64(0, 1);
const C4: (u64, bool) = overflowing_sub_u64(0, 1);
const C5: Option<i64> = checked_signed_diff_u64(10, 2);

#[test]
fn const_context() {
    assert_eq!(C1, Some(3));
    assert_eq!(C2, 0);
    assert_eq!(C3, u64::MAX);
    assert_eq!(C4, (u64::MAX, true));
    assert_eq!(C5, Some(8));
}

#[test]
fn checked_sub() {
    assert_eq!(checked_sub_u64(1, 2), None);
    assert_eq!(checked_sub_u64(1, -2), Some(3));
    assert_eq!(checked_sub_u64(u64::MAX - 2, -4), None);
    assert_eq!(checked_sub_u64(0, i64::MIN), Some(9_223_372_036_854_775_808));
    assert_eq!(checked_sub_u64(u64::MAX, i64::MAX), Some(9_223_372_036_854_775_808));
}

#[test]
fn saturating_sub() {
    assert_eq!(saturating_sub_u64(0, 1), 0);
    assert_eq!(saturating_sub_u64(0, -1), 1);
    assert_eq!(saturating_sub_u64(u64::MAX, -1), u64::MAX);
    assert_eq!(saturating_sub_u64(10, 5), 5);
    assert_eq!(saturating_sub_u64(0, i64::MIN), 9_223_372_036_854_775_808);
}

#[test]
fn wrapping_sub() {
    assert_eq!(wrapping_sub_u64(0, 1), u64::MAX);
    assert_eq!(wrapping_sub_u64(0, -1), 1);
    assert_eq!(wrapping_sub_u64(u64::MAX, -1), 0);
    assert_eq!(wrapping_sub_u64(1, -2), 3);
    assert_eq!(wrapping_sub_u64(0, i64::MIN), 9_223_372_036_854_775_808);
}

#[test]
fn overflowing_sub() {
    assert_eq!(overflowing_sub_u64(0, 1), (u64::MAX, true));
    assert_eq!(overflowing_sub_u64(1, -2), (3, false));
    assert_eq!(overflowing_sub_u64(u64::MAX, -1), (0, true));
    assert_eq!(overflowing_sub_u64(0, i64::MIN), (9_223_372_036_854_775_808, false));
}

#[test]
fn checked_signed_diff() {
    assert_eq!(checked_signed_diff_u64(10, 2), Some(8));
    assert_eq!(checked_signed_diff_u64(2, 10), Some(-8));
    assert_eq!(checked_signed_diff_u64(u64::MAX, u64::MAX), Some(0));
    assert_eq!(checked_signed_diff_u64(u64::MAX, 0), None);
    assert_eq!(checked_signed_diff_u64(0, u64::MAX), None);
    assert_eq!(
        checked_signed_diff_u64(i64::MAX as u64, u64::MAX),
        Some(i64::MIN)
    );
}
