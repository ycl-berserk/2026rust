use std::fs::{File, TryLockError};
use std::io::{self, Write};

pub fn try_append(file: &File, data: &[u8]) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            let mut handle = file;
            handle.write_all(data)?;
            handle.flush()?;
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
