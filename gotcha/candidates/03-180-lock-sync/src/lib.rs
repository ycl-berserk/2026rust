use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_and_sync(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.sync_all()?;
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
