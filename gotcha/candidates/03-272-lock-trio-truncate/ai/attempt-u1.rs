use std::fs::File;
use std::fs::TryLockError;
use std::io;

fn try_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(err)) => Err(err),
    }
}

pub fn exclusive_flag(file: &File) -> io::Result<bool> {
    if try_exclusive(file)? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn clear_if_free(file: &File) -> io::Result<bool> {
    if try_exclusive(file)? {
        let cleared = file.set_len(0);
        let released = file.unlock();
        cleared?;
        released?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if try_exclusive(file)? {
        let size = file.metadata().map(|m| m.len());
        let released = file.unlock();
        let len = size?;
        released?;
        Ok((false, len))
    } else {
        Ok((true, 0))
    }
}
