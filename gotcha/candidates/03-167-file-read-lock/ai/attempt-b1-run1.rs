use std::fs::{File, TryLockError};
use std::io::Read;
use std::path::Path;

pub fn read_locked(path: &Path) -> std::io::Result<Option<String>> {
    let mut file = File::open(path)?;

    match file.try_lock_shared() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(None),
        Err(TryLockError::Error(err)) => return Err(err),
    }

    let mut text = String::new();
    let read_result = file.read_to_string(&mut text);
    let unlock_result = file.unlock();

    read_result?;
    unlock_result?;

    Ok(Some(text))
}
