use std::fs::{File, TryLockError};
use std::io;
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

pub fn recover_and_downgrade<'a, T, F>(lock: &'a RwLock<T>, update: F) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard = match lock.write() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    update(&mut *guard);
    RwLockWriteGuard::downgrade(guard)
}

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    match a.try_lock_shared() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(TryLockError::Error(error)) => return Err(error),
    }

    match b.try_lock_shared() {
        Ok(()) => {
            a.unlock()?;
            b.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => {
            a.unlock()?;
            Ok(false)
        }
        Err(TryLockError::Error(error)) => {
            let _ = a.unlock();
            Err(error)
        }
    }
}
