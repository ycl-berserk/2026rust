use std::fs::TryLockError;
use std::io;

#[allow(unreachable_patterns)]
pub fn try_lock_shared(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Err(io::Error::new(
            io::ErrorKind::Other,
            "unexpected lock error",
        )),
    }
}

pub fn lock_shared(file: &std::fs::File) -> std::io::Result<()> {
    file.lock_shared()
}

pub fn unlock(file: &std::fs::File) -> std::io::Result<()> {
    file.unlock()
}
