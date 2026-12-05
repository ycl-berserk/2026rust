use std::sync::{PoisonError, RwLock, RwLockReadGuard};

pub fn recover_read<'a, T>(lock: &'a RwLock<T>) -> RwLockReadGuard<'a, T> {
    lock.read().unwrap_or_else(PoisonError::into_inner)
}

pub fn recover_write_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard = lock.write().unwrap_or_else(PoisonError::into_inner);
    update(&mut *guard);
    guard.downgrade()
}
