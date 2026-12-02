use std::fs::{File, TryLockError};
use std::io::{self, Write};

pub fn try_flush(file: &mut File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(TryLockError::Error(err)) => return Err(err),
    }

    let flushed = file.flush();
    let unlocked = file.unlock();

    match (flushed, unlocked) {
        (Ok(()), Ok(())) => Ok(true),
        (Err(err), _) => Err(err),
        (Ok(()), Err(err)) => Err(err),
    }
}
