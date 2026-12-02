use std::fs::{File, TryLockError};
use std::io::{self, Write};

pub fn try_flush(file: &mut File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.flush()?;
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
