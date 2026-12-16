use std::fs::File;
use std::io;
use std::path::Path;

fn probe_lock(file: &File, shared: bool) -> io::Result<bool> {
    let result = if shared {
        file.try_lock_shared()
    } else {
        file.try_lock()
    };
    match result {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(std::fs::TryLockError::Error(e)) => Err(e),
        Err(_) => Ok(false),
    }
}

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    probe_lock(file, false)
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    probe_lock(file, true)
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata().map(|metadata| metadata.len());
            file.unlock()?;
            Ok((false, len?))
        }
        Err(std::fs::TryLockError::Error(e)) => Err(e),
        Err(_) => Ok((true, 0)),
    }
}

#[cfg(windows)]
pub fn open_exclusive(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;

    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true).create(true).share_mode(0);
    options.open(path)
}

#[cfg(not(windows))]
pub fn open_exclusive(path: &Path) -> io::Result<File> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)
}
