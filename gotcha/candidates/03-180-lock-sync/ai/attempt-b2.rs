use std::fs::{File, TryLockError};
use std::io;

#[allow(unreachable_patterns)]
pub fn try_lock_and_sync(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            let sync_result = file.sync_all();
            let unlock_result = file.unlock();
            sync_result.and(unlock_result)?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Err(io::Error::other("unknown file lock error")),
    }
}
