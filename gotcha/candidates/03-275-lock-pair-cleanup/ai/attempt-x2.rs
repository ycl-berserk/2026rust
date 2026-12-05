use std::fs::{File, TryLockError};
use std::io;

pub fn lock_both(a: &File, b: &File) -> io::Result<bool> {
    match a.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(TryLockError::Error(e)) => return Err(e),
    }

    match b.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            let _ = a.unlock();
            return Ok(false);
        }
        Err(TryLockError::Error(e)) => {
            let _ = a.unlock();
            return Err(e);
        }
    }

    let ra = a.unlock();
    let rb = b.unlock();
    ra.and(rb)
}
