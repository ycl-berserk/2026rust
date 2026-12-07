use std::fs::{File, TryLockError};
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            let _ = file.unlock();
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(err) => Err(err.into()),
    }
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => {
            let _ = file.unlock();
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(err) => Err(err.into()),
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata().map(|m| m.len());
            let _ = file.unlock();
            match len {
                Ok(len) => Ok((false, len)),
                Err(err) => Err(err),
            }
        }
        Err(TryLockError::WouldBlock) => Ok((true, 0)),
        Err(err) => Err(err.into()),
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
                    Err(actual) => current = actual,
                }
            }
            None => return Err(current),
        }
    }
}
