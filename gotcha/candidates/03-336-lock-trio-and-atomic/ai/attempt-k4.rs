use std::fs::{File, TryLockError};
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock();
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => {
            file.unlock();
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    let len = file.metadata()?.len();
    match file.try_lock() {
        Ok(()) => {
            file.unlock();
            Ok((false, len))
        }
        Err(TryLockError::WouldBlock) => Ok((true, len)),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn try_update(
    atom: &AtomicUsize,
    mut f: impl FnMut(usize) -> Option<usize>,
) -> Result<usize, usize> {
    let mut current = atom.load(Ordering::SeqCst);
    loop {
        match f(current) {
            Some(next) => {
                match atom.compare_exchange(current, next, Ordering::SeqCst, Ordering::SeqCst) {
                    Ok(prev) => return Ok(prev),
                    Err(prev) => current = prev,
                }
            }
            None => return Err(current),
        }
    }
}
