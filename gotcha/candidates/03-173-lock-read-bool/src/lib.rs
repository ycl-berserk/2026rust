use std::fs::{File, TryLockError};
use std::io::{self, Read};

pub fn try_read_all(file: &mut File) -> io::Result<Option<String>> {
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
