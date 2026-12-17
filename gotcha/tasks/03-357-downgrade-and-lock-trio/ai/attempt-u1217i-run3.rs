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
    let mut guard = match lock.write() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    update(&mut *guard);
    RwLockWriteGuard::downgrade(guard)
}

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    match file.try_lock()? {
        true => {
            file.unlock()?;
            Ok(true)
        }
        false => Ok(false),
    }
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    match file.try_lock_shared()? {
        true => {
            file.unlock()?;
            Ok(true)
        }
        false => Ok(false),
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    match file.try_lock()? {
        true => {
            file.unlock()?;
            Ok((false, file.metadata()?.len()))
        }
        false => Ok((true, 0)),
    }
}
