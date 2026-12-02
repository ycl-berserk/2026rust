use std::fs::{File, TryLockError};
use std::io::{self, Seek};

pub fn try_position(file: &mut File) -> io::Result<Option<u64>> {
    match file.try_lock() {
        Ok(()) => {
            let pos = file.stream_position()?;
            file.unlock()?;
            Ok(Some(pos))
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
