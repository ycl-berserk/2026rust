use std::fs::{File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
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

pub fn open_exclusive(path: &Path) -> std::io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(path)
}
