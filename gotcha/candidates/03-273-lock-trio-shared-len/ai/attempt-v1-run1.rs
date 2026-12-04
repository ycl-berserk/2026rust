use std::fs::{File, TryLockError};
use std::io;

pub fn exclusive_flag(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(e) => Err(io::Error::other(e)),
    }
}

pub fn shared_flag(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(e) => Err(io::Error::other(e)),
    }
}

pub fn shared_len(file: &File) -> io::Result<(bool, u64)> {
    match file.try_lock_shared() {
        Ok(()) => {
            let len = match file.metadata() {
                Ok(meta) => meta.len(),
                Err(e) => {
                    let _ = file.unlock();
                    return Err(e);
                }
            };
            file.unlock()?;
            Ok((false, len))
        }
        Err(TryLockError::WouldBlock) => Ok((true, 0)),
        Err(e) => Err(io::Error::other(e)),
    }
}
