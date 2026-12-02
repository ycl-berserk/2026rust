use std::ffi::CStr;
use std::fs::TryLockError;
use std::io;

pub fn try_lock_exclusive(file: &std::fs::File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn lock_exclusive(file: &std::fs::File) -> io::Result<()> {
    file.lock()
}

pub fn unlock(file: &std::fs::File) -> io::Result<()> {
    file.unlock()
}

pub fn path_equals<P>(path: P, text: &str) -> bool
where
    P: PartialEq<str>,
{
    PartialEq::<str>::eq(&path, text)
}

pub fn cstring_equals<C>(cstring: C, cstr: &CStr) -> bool
where
    C: PartialEq<CStr>,
{
    PartialEq::<CStr>::eq(&cstring, cstr)
}
