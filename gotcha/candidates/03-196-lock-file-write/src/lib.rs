use std::fs::{OpenOptions, TryLockError};
use std::io::{self, Seek, SeekFrom, Write};
use std::path::Path;

pub fn try_write_path(path: &Path, data: &[u8]) -> io::Result<bool> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => {
            file.seek(SeekFrom::Start(0))?;
            file.set_len(0)?;
            file.write_all(data)?;
            file.flush()?;
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
