use std::fs::{File, TryLockError};
use std::io;

pub fn try_len(file: &File) -> io::Result<Option<u64>> {
    if let Err(err) = file.try_lock_shared() {
        return match err {
            TryLockError::WouldBlock => Ok(None),
            TryLockError::Error(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(None),
            TryLockError::Error(e) => Err(e),
        };
    }

    let len = file.metadata().map(|m| m.len());
    let _ = file.unlock();
    len.map(Some)
}
