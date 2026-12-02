use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_str(file: &File) -> io::Result<&'static str> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok("free")
        }
        Err(TryLockError::WouldBlock) => Ok("busy"),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
