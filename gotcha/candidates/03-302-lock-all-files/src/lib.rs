use std::fs::{File, TryLockError};
use std::io;

pub fn lock_all(files: &[&File]) -> io::Result<bool> {
    let mut acquired: Vec<&File> = Vec::new();
    for file in files {
        match file.try_lock() {
            Ok(()) => acquired.push(file),
            Err(TryLockError::WouldBlock) => {
                for held in acquired {
                    held.unlock()?;
                }
                return Ok(false);
            }
            Err(TryLockError::Error(error)) => {
                for held in acquired {
                    let _ = held.unlock();
                }
                return Err(error);
            }
        }
    }
    for held in acquired {
        held.unlock()?;
    }
    Ok(true)
}
