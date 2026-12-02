use std::fs::{File, TryLockError};
use std::io;

pub fn lock_nested(file: &File) -> io::Result<Result<(), ()>> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(Ok(()))
        }
        Err(TryLockError::WouldBlock) => Ok(Err(())),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
