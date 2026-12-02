use std::fs::TryLockError;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockState {
    Free,
    Busy,
}

pub fn lock_state(file: &std::fs::File) -> std::io::Result<LockState> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(LockState::Free)
        }
        Err(TryLockError::WouldBlock) => Ok(LockState::Busy),
        Err(TryLockError::Error(e)) => Err(e),
        #[allow(unreachable_patterns)]
        Err(_) => Err(io::Error::other("unknown lock error")),
    }
}
