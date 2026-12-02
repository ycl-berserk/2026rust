use std::fs::{File, TryLockError};
use std::io;

#[allow(unreachable_patterns)]
fn try_lock_exclusive(f: &File) -> io::Result<bool> {
    match f.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
        Err(e) => Err(io::Error::other(e)),
    }
}

fn unlock_quietly(f: &File) {
    let _ = f.unlock();
}

pub fn lock_both(a: &std::fs::File, b: &std::fs::File) -> std::io::Result<bool> {
    if !try_lock_exclusive(a)? {
        return Ok(false);
    }

    match try_lock_exclusive(b) {
        Ok(true) => Ok(true),
        Ok(false) => {
            unlock_quietly(a);
            Ok(false)
        }
        Err(e) => {
            unlock_quietly(a);
            Err(e)
        }
    }
}
