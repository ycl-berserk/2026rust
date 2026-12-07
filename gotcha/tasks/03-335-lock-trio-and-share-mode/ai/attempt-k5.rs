use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    let got = file.try_lock()?;
    if got {
        file.unlock()?;
    }
    Ok(got)
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    let got = file.try_lock_shared()?;
    if got {
        file.unlock()?;
    }
    Ok(got)
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if file.try_lock()? {
        file.unlock()?;
        return Ok((false, file.metadata()?.len()));
    }
    Ok((true, 0))
}

pub fn open_exclusive(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .share_mode(0)
        .open(path)
}
