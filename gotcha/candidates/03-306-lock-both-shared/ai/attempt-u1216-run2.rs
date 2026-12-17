use std::fs::{File, TryLockError};
use std::io;

#[allow(unreachable_patterns)]
fn try_shared_lock(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Err(io::Error::other("unknown file locking error")),
    }
}

fn release_both(a: &File, b: &File) -> io::Result<()> {
    let ra = a.unlock();
    let rb = b.unlock();
    ra.and_then(|_| rb)
}

pub fn lock_both_shared(a: &File, b: &File) -> std::io::Result<bool> {
    if !try_shared_lock(a)? {
        return Ok(false);
    }

    match try_shared_lock(b) {
        Ok(true) => {}
        Ok(false) => {
            a.unlock()?;
            return Ok(false);
        }
        Err(e) => {
            let _ = a.unlock();
            return Err(e);
        }
    }

    release_both(a, b)?;
    Ok(true)
}
