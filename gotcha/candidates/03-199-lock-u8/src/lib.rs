use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_code(file: &File) -> io::Result<u8> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(1)
        }
        Err(TryLockError::WouldBlock) => Ok(0),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
