use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_tuple(file: &File) -> io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata()?.len();
            file.unlock()?;
            Ok((true, len))
        }
        Err(TryLockError::WouldBlock) => Ok((false, 0)),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
