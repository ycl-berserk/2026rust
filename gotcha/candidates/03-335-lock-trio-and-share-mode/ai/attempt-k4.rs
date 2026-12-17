use std::fs::File;
use std::io;
use std::path::Path;

#[cfg(windows)]
use std::fs::OpenOptions;
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;

#[cfg(windows)]
pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

#[cfg(windows)]
pub fn shared_ok(file: &File) -> io::Result<bool> {
    if file.try_lock_shared()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

#[cfg(windows)]
pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if file.try_lock()? {
        let len = file.metadata()?.len();
        file.unlock()?;
        Ok((false, len))
    } else {
        Ok((true, 0))
    }
}

#[cfg(windows)]
pub fn open_exclusive(path: &Path) -> io::Result<File> {
    // dwShareMode = 0 (FILE_SHARE_NONE): 这个句柄存活期间，任何其它 open 都会
    // 因共享冲突 (ERROR_SHARING_VIOLATION) 失败；句柄 drop 后即恢复。
    OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(path)
}

#[cfg(not(windows))]
fn unsupported() -> io::Error {
    io::Error::new(io::ErrorKind::Unsupported, "only supported on Windows")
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
