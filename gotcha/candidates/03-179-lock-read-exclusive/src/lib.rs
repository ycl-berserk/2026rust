use std::fs::{File, TryLockError};
use std::io::{self, Read};

pub fn try_read_exclusive(file: &mut File) -> io::Result<Option<String>> {
    match file.try_lock() {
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
