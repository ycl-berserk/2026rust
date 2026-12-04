use std::fs::{File, TryLockError};
use std::io;

#[allow(unreachable_patterns)]
fn lock_state(result: Result<(), TryLockError>) -> io::Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Err(io::Error::other("unknown file lock error")),
    }
}

pub fn exclusive_flag(file: &File) -> io::Result<bool> {
    let acquired = lock_state(file.try_lock())?;
    if acquired {
        file.unlock()?;
    }
    Ok(acquired)
}

pub fn shared_flag(file: &File) -> io::Result<bool> {
    let acquired = lock_state(file.try_lock_shared())?;
    if acquired {
        file.unlock()?;
    }
    Ok(acquired)
}

pub fn busy_option(file: &File) -> io::Result<Option<bool>> {
    let acquired = lock_state(file.try_lock())?;
    if acquired {
        file.unlock()?;
        Ok(Some(false))
    } else {
        Ok(Some(true))
    }
}
