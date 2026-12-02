use std::fs::{File, TryLockError};
use std::io::{self, Read};
use std::path::Path;

pub fn read_locked(path: &Path) -> io::Result<Option<String>> {
    let mut file = File::open(path)?;
    match file.try_lock_shared() {
        Ok(()) => {
            let mut text = String::new();
            file.read_to_string(&mut text)?;
            file.unlock()?;
            Ok(Some(text))
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
