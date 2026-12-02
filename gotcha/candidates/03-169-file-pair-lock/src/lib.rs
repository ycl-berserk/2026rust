use std::fs::{File, TryLockError};
use std::io;

fn try_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn lock_both(a: &File, b: &File) -> io::Result<bool> {
    if !try_exclusive(a)? {
        return Ok(false);
    }

    match try_exclusive(b) {
        Ok(true) => Ok(true),
        Ok(false) => {
            a.unlock()?;
            Ok(false)
        }
        Err(error) => {
            let _ = a.unlock();
            Err(error)
        }
    }
}
