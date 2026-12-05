use std::fs::{File, TryLockError};
use std::io;

fn unlock_prefix(files: &[&File], count: usize) {
    for f in &files[..count] {
        let _ = f.unlock();
    }
}

pub fn lock_all(files: &[&File]) -> io::Result<bool> {
    for (i, file) in files.iter().enumerate() {
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                unlock_prefix(files, i);
                return Ok(false);
            }
            Err(TryLockError::Error(e)) => {
                unlock_prefix(files, i);
                return Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {
                unlock_prefix(files, i);
                return Err(io::Error::other("unknown file lock error"));
            }
        }
    }

    unlock_prefix(files, files.len());
    Ok(true)
}
