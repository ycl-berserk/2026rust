use task::{add_with_carry, mul_with_carry, sub_with_borrow};

#[test]
fn add_carry() {
    assert_eq!(add_with_carry(1, 2, false), (3, false));
    assert_eq!(add_with_carry(1, 2, true), (4, false));
    assert_eq!(add_with_carry(u32::MAX, 0, false), (u32::MAX, false));
    assert_eq!(add_with_carry(u32::MAX, 0, true), (0, true));
    assert_eq!(add_with_carry(u32::MAX, 1, false), (0, true));
    assert_eq!(add_with_carry(u32::MAX, u32::MAX, true), (u32::MAX, true));
}

#[test]
fn sub_borrow() {
    assert_eq!(sub_with_borrow(3, 2, false), (1, false));
    assert_eq!(sub_with_borrow(3, 2, true), (0, false));
    assert_eq!(sub_with_borrow(0, 1, false), (u32::MAX, true));
    assert_eq!(sub_with_borrow(0, 0, true), (u32::MAX, true));
    assert_eq!(sub_with_borrow(5, 0, false), (5, false));
}

#[test]
fn mul_carry() {
    assert_eq!(mul_with_carry(5, 2, 0), (10, 0));
    assert_eq!(mul_with_carry(5, 2, 10), (20, 0));
    assert_eq!(mul_with_carry(1_000_000_000, 10, 0), (1_410_065_408, 2));
    assert_eq!(mul_with_carry(1_000_000_000, 10, 10), (1_410_065_418, 2));
    assert_eq!(
        mul_with_carry(u32::MAX, u32::MAX, u32::MAX),
        (0, u32::MAX)
    );
}

