use std::fs::{File, TryLockError};
use std::io;

pub fn lock_option(file: &File) -> io::Result<Option<bool>> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(Some(true))
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
