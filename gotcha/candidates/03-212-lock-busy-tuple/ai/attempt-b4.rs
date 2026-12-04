use std::fs::{File, TryLockError};
use std::io;

pub fn is_busy_tuple(file: &File) -> io::Result<(bool, u64)> {
    let len = file.metadata()?.len();

    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok((false, len))
        }
        Err(TryLockError::WouldBlock) => Ok((true, len)),
        Err(TryLockError::Error(e)) => Err(e),
        Err(e) => Err(io::Error::other(format!("unhandled lock error: {e:?}"))),
    }
}
