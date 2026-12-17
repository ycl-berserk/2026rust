use std::fs::{File, TryLockError};
use std::io;
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard = lock.write().unwrap_or_else(PoisonError::into_inner);
    update(&mut *guard);
    RwLockWriteGuard::downgrade(guard)
}

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    match a.try_lock_shared() {
        Ok(()) => {}
        Err(TryLockError::Error(e)) => return Err(e),
        Err(TryLockError::WouldBlock) | Err(_) => return Ok(false),
    }

    match b.try_lock_shared() {
        Ok(()) => {}
        Err(TryLockError::Error(e)) => {
            a.unlock()?;
            return Err(e);
        }
        Err(TryLockError::WouldBlock) | Err(_) => {
            a.unlock()?;
            return Ok(false);
        }
    }

    let unlocked_a = a.unlock();
    let unlocked_b = b.unlock();
    unlocked_a?;
    unlocked_b?;
    Ok(true)
}
