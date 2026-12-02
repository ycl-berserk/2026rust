use std::fs::{File, TryLockError};
use std::io;

pub fn is_busy_code(file: &File) -> io::Result<u8> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(0)
        }
        Err(TryLockError::WouldBlock) => Ok(1),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
