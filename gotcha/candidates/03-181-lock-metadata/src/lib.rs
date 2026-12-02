use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_metadata(file: &File) -> io::Result<Option<(u64, bool)>> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata()?.len();
            file.unlock()?;
            Ok(Some((len, len == 0)))
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
