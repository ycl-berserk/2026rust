pub fn lock_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(Some(true))
        }
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}
