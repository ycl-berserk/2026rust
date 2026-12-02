use std::fs::{OpenOptions, TryLockError};
use std::io::{self, Write};
use std::path::Path;

pub fn append_line(path: &Path, line: &str) -> io::Result<bool> {
    let mut file = OpenOptions::new()
        .read(true)
        .create(true)
        .append(true)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => {
            file.write_all(line.as_bytes())?;
            file.write_all(b"\n")?;
            file.flush()?;
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
