use std::fs::{File, TryLockError};
use std::io;

pub fn exclusive_option(file: &File) -> io::Result<Option<bool>> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(Some(true))
        }
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Ok(Some(false)),
    }
}

pub fn shared_option(file: &File) -> io::Result<Option<bool>> {
    match file.try_lock_shared() {
        Ok(()) => {
            file.unlock()?;
            Ok(Some(true))
        }
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Ok(Some(false)),
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok((false, file.metadata()?.len()))
        }
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Ok((true, 0)),
    }
}
