use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_shared(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn lock_shared(file: &File) -> io::Result<()> {
    file.lock_shared()
}

pub fn unlock(file: &File) -> io::Result<()> {
    file.unlock()
}
