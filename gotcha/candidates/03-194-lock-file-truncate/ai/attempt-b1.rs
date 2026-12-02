use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::Path;

pub fn try_truncate_path(path: &Path) -> io::Result<bool> {
    let file: File = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;

    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(TryLockError::Error(e)) => return Err(e),
        Err(_) => return Err(io::Error::other("unknown file lock error")),
    }

    let truncated = file.set_len(0);
    let unlocked = file.unlock();

    truncated?;
    unlocked?;

    Ok(true)
}
