use std::fs::{File, TryLockError};
use std::io::{self, Seek, SeekFrom, Write};

pub fn try_write(file: &mut File, data: &[u8]) -> io::Result<bool> {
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
