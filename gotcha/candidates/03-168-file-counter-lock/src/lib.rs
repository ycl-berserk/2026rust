use std::fs::{OpenOptions, TryLockError};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

pub fn increment_counter(path: &Path) -> io::Result<Option<u64>> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)?;

    match file.try_lock() {
        Ok(()) => {
            let mut text = String::new();
            file.read_to_string(&mut text)?;
            let current = if text.trim().is_empty() {
                0
            } else {
                text.trim()
                    .parse::<u64>()
                    .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "not a u64"))?
            };
            let next = current.checked_add(1).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "counter overflow")
            })?;

            file.seek(SeekFrom::Start(0))?;
            file.set_len(0)?;
            write!(file, "{next}")?;
            file.flush()?;
            file.unlock()?;
            Ok(Some(next))
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
