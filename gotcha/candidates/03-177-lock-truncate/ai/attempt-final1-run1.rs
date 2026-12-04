use std::fs::{File, TryLockError};
use std::io;

#[allow(unreachable_patterns)]
pub fn try_truncate(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(TryLockError::Error(e)) => return Err(e),
        Err(_) => return Err(io::Error::other("failed to acquire exclusive lock")),
    }

    let truncated = file.set_len(0);
    let unlocked = file.unlock();

    match (truncated, unlocked) {
        (Ok(()), Ok(())) => Ok(true),
        (Err(e), _) => Err(e),
        (_, Err(e)) => Err(e),
    }
}
