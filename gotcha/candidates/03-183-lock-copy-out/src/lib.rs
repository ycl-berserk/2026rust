use std::fs::{File, TryLockError};
use std::io::{self, Read};

pub fn try_copy_out(file: &mut File, out: &mut Vec<u8>) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.read_to_end(out)?;
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
