use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_and_len(file: &File) -> io::Result<Option<u64>> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata()?.len();
            file.unlock()?;
            Ok(Some(len))
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
