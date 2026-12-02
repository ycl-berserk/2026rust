use std::fs::{File, TryLockError};
use std::io::{self, Seek, SeekFrom, Write};

pub fn try_write_parts(file: &mut File, parts: &[&[u8]]) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.seek(SeekFrom::Start(0))?;
            file.set_len(0)?;
            for part in parts {
                file.write_all(part)?;
            }
            file.flush()?;
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
