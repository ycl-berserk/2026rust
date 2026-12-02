pub fn add_with_carry(a: u32, b: u32, carry: bool) -> (u32, bool) {
    let sum = a as u64 + b as u64 + carry as u64;
    (sum as u32, sum > u32::MAX as u64)
}

pub fn sub_with_borrow(a: u32, b: u32, borrow: bool) -> (u32, bool) {
    let diff = a as i64 - b as i64 - borrow as i64;
    (diff as u32, diff < 0)
}

pub fn mul_with_carry(a: u32, b: u32, carry: u32) -> (u32, u32) {
    let product = a as u64 * b as u64 + carry as u64;
    (product as u32, (product >> 32) as u32)
}
