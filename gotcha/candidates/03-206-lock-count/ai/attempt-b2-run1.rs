pub fn lock_count(file: &std::fs::File) -> std::io::Result<u32> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(1)
        }
        Err(std::fs::TryLockError::WouldBlock) => Ok(0),
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}
