use std::fs::{File, TryLockError};
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockState {
    Acquired,
    Busy,
}

pub fn try_exclusive(file: &File) -> io::Result<LockState> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(LockState::Acquired)
        }
        Err(TryLockError::WouldBlock) => Ok(LockState::Busy),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn try_shared(file: &File) -> io::Result<LockState> {
    match file.try_lock_shared() {
        Ok(()) => {
            file.unlock()?;
            Ok(LockState::Acquired)
        }
        Err(TryLockError::WouldBlock) => Ok(LockState::Busy),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
