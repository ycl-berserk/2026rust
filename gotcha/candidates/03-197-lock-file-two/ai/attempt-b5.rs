use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::Path;

fn open_rw_create(path: &Path) -> io::Result<File> {
    OpenOptions::new().read(true).write(true).create(true).open(path)
}

fn release(file: &File) {
    let _ = file.unlock();
}

pub fn try_lock_two_paths(a: &Path, b: &Path) -> io::Result<bool> {
    let fa = open_rw_create(a)?;
    let fb = open_rw_create(b)?;

    if let Err(e) = fa.try_lock() {
        return match e {
            TryLockError::WouldBlock => Ok(false),
            TryLockError::Error(e) => Err(e),
        };
    }

    match fb.try_lock() {
        Ok(()) => {
            release(&fa);
            release(&fb);
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => {
            release(&fa);
            Ok(false)
        }
        Err(TryLockError::Error(e)) => {
            release(&fa);
            Err(e)
        }
    }
}
