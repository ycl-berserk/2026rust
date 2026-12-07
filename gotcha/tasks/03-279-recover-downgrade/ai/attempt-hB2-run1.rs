use std::sync::{PoisonError, RwLock, RwLockReadGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut write_guard = lock.write().unwrap_or_else(PoisonError::into_inner);
    update(&mut *write_guard);
    write_guard.downgrade()
}
