use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard: RwLockWriteGuard<'a, T> = lock.write().unwrap_or_else(PoisonError::into_inner);

    update(&mut *guard);

    RwLockWriteGuard::downgrade(guard)
}
