#![forbid(unsafe_code)]

use std::fs::{File, TryLockError};
use std::io;

fn probe_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

fn probe_shared(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn exclusive_flag(file: &std::fs::File) -> std::io::Result<bool> {
    probe_exclusive(file)
}

pub fn shared_flag(file: &std::fs::File) -> std::io::Result<bool> {
    probe_shared(file)
}

pub fn busy_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    probe_exclusive(file).map(|acquired| Some(!acquired))
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    if probe_exclusive(file)? {
        let len = file.metadata()?.len();
        Ok((false, len))
    } else {
        Ok((true, 0))
    }
}
