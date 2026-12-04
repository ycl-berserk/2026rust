use std::fs::{File, TryLockError};
use std::io;

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    match a.try_lock_shared() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(TryLockError::Io(err)) => return Err(err),
    }

    match b.try_lock_shared() {
        Ok(()) => {
            let _ = b.unlock();
            let _ = a.unlock();
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => {
            let _ = a.unlock();
            Ok(false)
        }
        Err(TryLockError::Io(err)) => {
            let _ = a.unlock();
            Err(err)
        }
    }
}
