use std::sync::{PoisonError, RwLock, RwLockReadGuard};

trait IntoReadGuard<'a, T> {
    fn into_read_guard(self) -> RwLockReadGuard<'a, T>;
}

impl<'a, T> IntoReadGuard<'a, T> for RwLockReadGuard<'a, T> {
    fn into_read_guard(self) -> RwLockReadGuard<'a, T> {
        self
    }
}

impl<'a, T> IntoReadGuard<'a, T> for std::sync::LockResult<RwLockReadGuard<'a, T>> {
    fn into_read_guard(self) -> RwLockReadGuard<'a, T> {
        self.unwrap_or_else(PoisonError::into_inner)
    }
}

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

    guard.downgrade().into_read_guard()
}
