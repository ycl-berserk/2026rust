use std::fs::{File, TryLockError};
use std::io;

pub fn lock_count(file: &File) -> io::Result<u32> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(1)
        }
        Err(TryLockError::WouldBlock) => Ok(0),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
