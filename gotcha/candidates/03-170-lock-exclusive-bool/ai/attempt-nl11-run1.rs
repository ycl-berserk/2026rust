pub fn try_lock_exclusive(file: &std::fs::File) -> std::io::Result<bool> {
    match std::fs::File::try_lock_exclusive(file) {
        Ok(()) => Ok(true),
        Err(std::fs::TryLockError::WouldBlock) => Ok(false),
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}

pub fn lock_exclusive(file: &std::fs::File) -> std::io::Result<()> {
    std::fs::File::lock_exclusive(file)
}

pub fn unlock(file: &std::fs::File) -> std::io::Result<()> {
    std::fs::File::unlock(file)
}
