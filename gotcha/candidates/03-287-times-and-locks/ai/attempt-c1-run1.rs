use std::fs::{FileTimes, OpenOptions, TryLockError};
use std::io;

pub fn touch_modified(
    path: &std::path::Path,
    modified: std::time::SystemTime,
) -> io::Result<()> {
    let file = OpenOptions::new().write(true).open(path)?;
    file.set_times(FileTimes::new().set_modified(modified))
}

pub fn exclusive_flag(file: &std::fs::File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn busy_len(file: &std::fs::File) -> io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            let len = file.metadata()?.len();
            Ok((false, len))
        }
        Err(TryLockError::WouldBlock) => Ok((true, 0)),
        Err(TryLockError::Error(e)) => Err(e),
    }
}
