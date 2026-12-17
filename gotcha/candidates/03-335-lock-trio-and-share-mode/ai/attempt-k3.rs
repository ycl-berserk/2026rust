#[cfg(windows)]
use std::fs::OpenOptions;
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;

#[cfg(windows)]
pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

#[cfg(windows)]
pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    if file.try_lock_shared()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

#[cfg(windows)]
pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    if !file.try_lock()? {
        return Ok((true, 0));
    }
    let len = file.metadata().map(|m| m.len());
    file.unlock()?;
    Ok((false, len?))
}

#[cfg(windows)]
pub fn open_exclusive(path: &std::path::Path) -> std::io::Result<std::fs::File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(path)
}

#[cfg(not(windows))]
pub fn exclusive_ok(_file: &std::fs::File) -> std::io::Result<bool> {
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
}

#[cfg(not(windows))]
pub fn shared_ok(_file: &std::fs::File) -> std::io::Result<bool> {
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
}

#[cfg(not(windows))]
pub fn busy_len(_file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
}

#[cfg(not(windows))]
pub fn open_exclusive(_path: &std::path::Path) -> std::io::Result<std::fs::File> {
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
}
