use std::fs::TryLockError;

pub fn try_lock_exclusive(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(err)) => Err(err),
    }
}

pub fn lock_exclusive(file: &std::fs::File) -> std::io::Result<()> {
    file.lock()
}

pub fn unlock(file: &std::fs::File) -> std::io::Result<()> {
    file.unlock()
}
