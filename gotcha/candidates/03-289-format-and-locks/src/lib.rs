use core::fmt::NumBuffer;
use std::fs::{File, TryLockError};
use std::io;

pub fn format_i64<'a>(n: i64, buf: &'a mut NumBuffer<i64>) -> &'a str {
    n.format_into(buf)
}

pub fn exclusive_flag(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok((false, file.metadata()?.len()))
        }
        Err(TryLockError::WouldBlock) => Ok((true, 0)),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
