use std::fs::File;
use std::io;
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard: RwLockWriteGuard<'a, T> = match lock.write() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    update(&mut *guard);
    RwLockWriteGuard::downgrade(guard)
}

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(true) => {
            file.unlock()?;
            Ok(true)
        }
        Ok(false) => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(true) => {
            file.unlock()?;
            Ok(true)
        }
        Ok(false) => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(true) => {
            file.unlock()?;
            Ok((false, file.metadata()?.len()))
        }
        Ok(false) => Ok((true, 0)),
        Err(e) => Err(e),
    }
}
