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

pub const fn hours(n: u64) -> std::time::Duration {
    std::time::Duration::from_hours(n)
}

pub const fn mins(n: u64) -> std::time::Duration {
    std::time::Duration::from_mins(n)
}
