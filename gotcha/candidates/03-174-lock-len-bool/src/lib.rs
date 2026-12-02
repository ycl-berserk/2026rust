use std::fs::{File, TryLockError};
use std::io;

pub fn try_len(file: &File) -> io::Result<Option<u64>> {
    match file.try_lock_shared() {
        Ok(()) => {
            let len = file.metadata()?.len();
            file.unlock()?;
            Ok(Some(len))
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
