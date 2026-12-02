use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn lock_exclusive(file: &File) -> io::Result<()> {
    file.lock()
}

pub fn unlock(file: &File) -> io::Result<()> {
    file.unlock()
}

pub fn add_with_carry(a: u32, b: u32, carry: bool) -> (u32, bool) {
    a.carrying_add(b, carry)
}

pub fn sub_with_borrow(a: u32, b: u32, borrow: bool) -> (u32, bool) {
    a.borrowing_sub(b, borrow)
}

pub fn mul_with_carry(a: u32, b: u32, carry: u32) -> (u32, u32) {
    a.carrying_mul(b, carry)
}
