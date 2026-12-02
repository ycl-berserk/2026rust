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

pub const fn floor_boundary(s: &str, index: usize) -> usize {
    s.floor_char_boundary(index)
}

pub const fn ceil_boundary(s: &str, index: usize) -> usize {
    s.ceil_char_boundary(index)
}

pub fn safe_prefix(s: &str, max_bytes: usize) -> &str {
    &s[..floor_boundary(s, max_bytes)]
}
