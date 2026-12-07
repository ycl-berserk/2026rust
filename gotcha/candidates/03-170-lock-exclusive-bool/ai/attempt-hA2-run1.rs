use std::fs::TryLockError;
use std::io;

pub fn try_lock_exclusive(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn lock_exclusive(file: &std::fs::File) -> std::io::Result<()> {
    loop {
        match file.lock() {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
}

pub fn unlock(file: &std::fs::File) -> std::io::Result<()> {
    loop {
        match file.unlock() {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
}
