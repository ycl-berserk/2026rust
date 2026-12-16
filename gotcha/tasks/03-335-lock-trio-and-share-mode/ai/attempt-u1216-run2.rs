use std::fs::File;
use std::io;
use std::path::Path;

#[cfg(windows)]
use std::fs::{OpenOptions, TryLockError};
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;

#[cfg(windows)]
fn to_io_error(e: TryLockError) -> io::Error {
    match e {
        TryLockError::Error(inner) => inner,
        other => io::Error::other(other.to_string()),
    }
}

#[cfg(windows)]
fn acquired(result: Result<(), TryLockError>) -> io::Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(e) => {
            let err = to_io_error(e);
            if err.kind() == io::ErrorKind::WouldBlock {
                Ok(false)
            } else {
                Err(err)
            }
        }
    }
}

#[cfg(windows)]
pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    let ok = acquired(file.try_lock())?;
    if ok {
        file.unlock()?;
    }
    Ok(ok)
}

#[cfg(windows)]
pub fn shared_ok(file: &File) -> io::Result<bool> {
    let ok = acquired(file.try_lock_shared())?;
    if ok {
        file.unlock()?;
    }
    Ok(ok)
}

#[cfg(windows)]
pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if !acquired(file.try_lock())? {
        return Ok((true, 0));
    }
    let meta = file.metadata();
    file.unlock()?;
    Ok((false, meta?.len()))
}

#[cfg(windows)]
pub fn open_exclusive(path: &Path) -> io::Result<File> {
    // share_mode(0) == FILE_SHARE_NONE：句柄存活期间其它打开一律失败
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .share_mode(0)
        .open(path)
}

#[cfg(not(windows))]
fn unsupported() -> io::Error {
    io::Error::new(io::ErrorKind::Unsupported, "windows-only file locking")
}

#[cfg(not(windows))]
pub fn exclusive_ok(_file: &File) -> io::Result<bool> {
    Err(unsupported())
}

#[cfg(not(windows))]
pub fn shared_ok(_file: &File) -> io::Result<bool> {
    Err(unsupported())
}

#[cfg(not(windows))]
pub fn busy_len(_file: &File) -> io::Result<(bool, u64)> {
    Err(unsupported())
}

#[cfg(not(windows))]
pub fn open_exclusive(_path: &Path) -> io::Result<File> {
    Err(unsupported())
}
