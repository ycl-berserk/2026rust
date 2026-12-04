use std::fs::{File, TryLockError};
use std::io;

pub fn try_truncate(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.set_len(0)?;
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
