use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_option(file: &File) -> io::Result<Option<()>> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(Some(()))
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
