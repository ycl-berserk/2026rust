use std::fs::{File, TryLockError};
use std::io;
use std::mem::MaybeUninit;
use std::rc::Rc;

pub fn rc_zeroed_block() -> Rc<MaybeUninit<[u8; 64]>> {
    Rc::new_zeroed()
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
