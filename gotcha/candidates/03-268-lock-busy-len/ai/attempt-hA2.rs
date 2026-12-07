use std::fs::TryLockError;

pub fn busy_and_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok((false, file.metadata()?.len()))
        }
        Err(TryLockError::WouldBlock) => Ok((true, 0)),
        Err(TryLockError::Error(e)) => Err(e),
        #[allow(unreachable_patterns)]
        Err(e) => Err(std::io::Error::other(format!("{e}"))),
    }
}
