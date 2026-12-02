use std::fs::TryLockError;

pub fn try_lock_option(file: &std::fs::File) -> std::io::Result<Option<()>> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(Some(()))
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(err) => Err(err.into()),
    }
}
