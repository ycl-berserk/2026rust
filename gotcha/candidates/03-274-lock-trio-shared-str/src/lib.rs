use std::fs::{File, TryLockError};
use std::io;

pub fn exclusive_flag(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn shared_flag(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn shared_str(file: &File) -> io::Result<&'static str> {
    match file.try_lock_shared() {
        Ok(()) => {
            file.unlock()?;
            Ok("free")
        }
        Err(TryLockError::WouldBlock) => Ok("busy"),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
