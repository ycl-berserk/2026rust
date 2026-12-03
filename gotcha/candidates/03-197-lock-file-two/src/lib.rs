use std::fs::{OpenOptions, TryLockError};
use std::io;
use std::path::Path;

fn try_exclusive(file: &std::fs::File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn try_lock_two_paths(a: &Path, b: &Path) -> io::Result<bool> {
    let file_a = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(a)?;
    let file_b = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(b)?;

    if !try_exclusive(&file_a)? {
        return Ok(false);
    }
    if !try_exclusive(&file_b)? {
        file_a.unlock()?;
        return Ok(false);
    }
    file_b.unlock()?;
    file_a.unlock()?;
    Ok(true)
}
