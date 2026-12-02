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

pub fn path_equals<P>(path: P, text: &str) -> bool
where
    P: PartialEq<str>,
{
    path == *text
}

pub fn cstring_equals<C>(cstring: C, cstr: &std::ffi::CStr) -> bool
where
    C: PartialEq<std::ffi::CStr>,
{
    cstring == *cstr
}
