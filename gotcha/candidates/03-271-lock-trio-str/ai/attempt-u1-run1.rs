use std::fs::File;
use std::io;

fn try_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(std::fs::TryLockError::WouldBlock) => Ok(false),
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}

pub fn exclusive_flag(file: &std::fs::File) -> std::io::Result<bool> {
    try_exclusive(file)
}

pub fn busy_str(file: &std::fs::File) -> std::io::Result<&'static str> {
    if try_exclusive(file)? {
        Ok("free")
    } else {
        Ok("busy")
    }
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    if try_exclusive(file)? {
        Ok((false, file.metadata()?.len()))
    } else {
        Ok((true, 0))
    }
}
