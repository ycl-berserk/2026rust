#![forbid(unsafe_code)]

use std::fs::{File, TryLockError};
use std::io;

fn unlock_all(locked: &[&File]) {
    for file in locked.iter().rev() {
        let _ = file.unlock();
    }
}

pub fn lock_all(files: &[&File]) -> io::Result<bool> {
    let mut locked: Vec<&File> = Vec::with_capacity(files.len());

    for &file in files {
        match file.try_lock() {
            Ok(()) => locked.push(file),
            Err(TryLockError::WouldBlock) => {
                unlock_all(&locked);
                return Ok(false);
            }
            Err(err) => {
                unlock_all(&locked);
                return Err(match err {
                    TryLockError::Error(e) => e,
                    _ => io::Error::other("failed to lock file"),
                });
            }
        }
    }

    unlock_all(&locked);
    Ok(true)
}
