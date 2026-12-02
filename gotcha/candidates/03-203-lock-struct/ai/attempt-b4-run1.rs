pub struct Locker;

impl Locker {
    pub fn try_lock(file: &std::fs::File) -> std::io::Result<bool> {
        use std::fs::TryLockError;

        match file.try_lock() {
            Ok(()) => {
                file.unlock()?;
                Ok(true)
            }
            Err(TryLockError::WouldBlock) => Ok(false),
            Err(TryLockError::Error(err)) => Err(err),
        }
    }
}
