use std::fs::{File, TryLockError};
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockState {
    Free,
    Busy,
}

pub fn lock_state(file: &File) -> io::Result<LockState> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(LockState::Free)
        }
        Err(TryLockError::WouldBlock) => Ok(LockState::Busy),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
