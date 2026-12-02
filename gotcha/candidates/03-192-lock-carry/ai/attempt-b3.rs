use std::fs::{File, TryLockError};
use std::io;

// ---------- 第 1 部分：排他锁 wrapper ----------

pub fn try_lock_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Ok(false),
    }
}

pub fn lock_exclusive(file: &File) -> io::Result<()> {
    file.lock()
}

pub fn unlock(file: &File) -> io::Result<()> {
    file.unlock()
}

// ---------- 第 2 部分：进位 / 借位 / 乘法 ----------

pub const fn add_with_carry(a: u32, b: u32, carry: bool) -> (u32, bool) {
    let c: u64 = if carry { 1 } else { 0 };
    let sum = a as u64 + b as u64 + c;
    ((sum & 0xFFFF_FFFF) as u32, sum > 0xFFFF_FFFF)
}

pub const fn sub_with_borrow(a: u32, b: u32, borrow: bool) -> (u32, bool) {
    let c: i64 = if borrow { 1 } else { 0 };
    let diff = a as i64 - b as i64 - c;
    ((diff & 0xFFFF_FFFF) as u32, diff < 0)
}

pub const fn mul_with_carry(a: u32, b: u32, carry: u32) -> (u32, u32) {
    let p = a as u64 * b as u64 + carry as u64;
    ((p & 0xFFFF_FFFF) as u32, (p >> 32) as u32)
}
