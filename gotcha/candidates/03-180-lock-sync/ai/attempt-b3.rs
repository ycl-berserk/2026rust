use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_and_sync(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            let sync_result = file.sync_all();
            let _ = file.unlock();
            sync_result.map(|()| true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}
