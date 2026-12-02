use std::fs::{File, TryLockError};
use std::io;

pub fn try_set_len(file: &File, len: u64) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.set_len(len)?;
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
