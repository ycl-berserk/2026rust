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

pub const fn checked_sub_u64(a: u64, b: i64) -> Option<u64> {
    a.checked_sub_signed(b)
}

pub const fn checked_signed_diff_u64(a: u64, b: u64) -> Option<i64> {
    a.checked_signed_diff(b)
}
