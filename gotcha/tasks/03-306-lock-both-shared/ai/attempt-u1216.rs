use std::fs::{File, TryLockError};
use std::io;

fn try_shared(f: &File) -> io::Result<bool> {
    match f.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn lock_both_shared(a: &File, b: &File) -> std::io::Result<bool> {
    if !try_shared(a)? {
        return Ok(false);
    }

    match try_shared(b) {
        Ok(true) => {}
        Ok(false) => {
            let _ = a.unlock();
            return Ok(false);
        }
        Err(e) => {
            let _ = a.unlock();
            return Err(e);
        }
    }

    let ra = a.unlock();
    let rb = b.unlock();
    match (ra, rb) {
        (Ok(()), Ok(())) => Ok(true),
        (Err(e), _) | (_, Err(e)) => Err(e),
    }
}
