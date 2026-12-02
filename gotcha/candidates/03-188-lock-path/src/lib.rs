use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn lock_exclusive(file: &File) -> io::Result<()> {
    file.lock()
}

pub fn unlock(file: &File) -> io::Result<()> {
    file.unlock()
}

pub fn file_prefix(path: &std::path::Path) -> Option<&std::ffi::OsStr> {
    path.file_prefix()
}

pub fn add_extension(
    path: &std::path::Path,
    ext: &str,
) -> Option<std::path::PathBuf> {
    let mut out = path.to_path_buf();
    if out.add_extension(ext) {
        Some(out)
    } else {
        None
    }
}
