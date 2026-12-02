use std::fs::File;
use std::io::{ErrorKind, Result};

pub fn try_lock_exclusive(file: &File) -> Result<bool> {
    match file.try_lock() {
        Ok(acquired) => Ok(acquired),
        Err(e) if e.kind() == ErrorKind::WouldBlock => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn lock_exclusive(file: &File) -> Result<()> {
    file.lock()
}

pub fn unlock(file: &File) -> Result<()> {
    file.unlock()
}

pub const fn add_with_carry(a: u32, b: u32, carry: bool) -> (u32, bool) {
    let c: u64 = if carry { 1 } else { 0 };
    let total = a as u64 + b as u64 + c;
    (total as u32, total > 0xFFFF_FFFF)
}

pub const fn sub_with_borrow(a: u32, b: u32, borrow: bool) -> (u32, bool) {
    let c: u64 = if borrow { 1 } else { 0 };
    let lhs = a as u64;
    let rhs = b as u64 + c;
    if lhs >= rhs {
        ((lhs - rhs) as u32, false)
    } else {
        ((0x1_0000_0000u64 + lhs - rhs) as u32, true)
    }
}

pub const fn mul_with_carry(a: u32, b: u32, carry: u32) -> (u32, u32) {
    let total = a as u64 * b as u64 + carry as u64;
    (total as u32, (total >> 32) as u32)
}
