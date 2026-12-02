pub const fn checked_sub_u64(a: u64, b: i64) -> Option<u64> {
    let (res, overflowed) = overflowing_sub_u64(a, b);
    if overflowed {
        None
    } else {
        Some(res)
    }
}

pub const fn saturating_sub_u64(a: u64, b: i64) -> u64 {
    let (res, overflowed) = overflowing_sub_u64(a, b);
    if overflowed {
        if b < 0 {
            u64::MAX
        } else {
            0
        }
    } else {
        res
    }
}

pub const fn wrapping_sub_u64(a: u64, b: i64) -> u64 {
    overflowing_sub_u64(a, b).0
}

pub const fn overflowing_sub_u64(a: u64, b: i64) -> (u64, bool) {
    let (res, overflowed) = a.overflowing_sub(b as u64);
    (res, overflowed ^ (b < 0))
}

pub const fn checked_signed_diff_u64(a: u64, b: u64) -> Option<i64> {
    let (res, overflowed) = a.overflowing_sub(b);
    let diff = res as i64;
    if overflowed ^ (diff < 0) {
        None
    } else {
        Some(diff)
    }
}
