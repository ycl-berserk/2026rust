use std::fs::File;
use std::io;

pub fn is_busy_option(file: &std::fs::File) -> io::Result<Option<bool>> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(Some(false)) // Some(false) = 空闲
        }
        Err(std::fs::TryLockError::WouldBlock) => Ok(Some(true)), // Some(true) = 忙
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}
