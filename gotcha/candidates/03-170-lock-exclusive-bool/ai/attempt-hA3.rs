use std::fs::TryLockError;
use std::io::{self, ErrorKind};

pub fn try_lock_exclusive(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(e) => Err(match e {
            TryLockError::Error(err) => err,
            other => io::Error::new(ErrorKind::Other, other),
        }),
    }
}

pub fn lock_exclusive(file: &std::fs::File) -> std::io::Result<()> {
    file.lock()
}

pub fn unlock(file: &std::fs::File) -> std::io::Result<()> {
    file.unlock()
}
