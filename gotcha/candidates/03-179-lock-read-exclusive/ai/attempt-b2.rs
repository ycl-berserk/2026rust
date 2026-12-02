use std::fs::{File, TryLockError};
use std::io::{self, Read};

pub fn try_read_exclusive(file: &mut File) -> io::Result<Option<String>> {
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(None),
        Err(TryLockError::Error(e)) => return Err(e),
    }

    let mut text = String::new();
    let read_result = file.read_to_string(&mut text);
    let unlock_result = file.unlock();

    read_result?;
    unlock_result?;

    Ok(Some(text))
}
