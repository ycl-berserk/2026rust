use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_and_len(file: &File) -> io::Result<Option<u64>> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata().map(|metadata| metadata.len());
            let _ = file.unlock();
            len.map(Some)
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
        #[allow(unreachable_patterns)]
        Err(_) => Ok(None),
    }
}
