use std::fs::TryLockError;

pub fn try_lock_and_len(file: &std::fs::File) -> std::io::Result<Option<u64>> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata().map(|m| m.len());
            let _ = file.unlock();
            len.map(Some)
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e),
    }
}
