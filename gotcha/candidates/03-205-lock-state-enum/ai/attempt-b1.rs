use std::fs::TryLockError;
use std::io;

pub enum LockState {
    Free,
    Busy,
}

pub fn lock_state(file: &std::fs::File) -> io::Result<LockState> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(LockState::Free)
        }
        Err(TryLockError::WouldBlock) => Ok(LockState::Busy),
        Err(TryLockError::Error(e)) => Err(e),
    }
}
