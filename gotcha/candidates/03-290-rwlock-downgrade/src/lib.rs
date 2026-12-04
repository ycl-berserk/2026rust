use std::sync::{RwLockReadGuard, RwLockWriteGuard};

pub fn update_and_downgrade<'a, T, F>(
    mut guard: RwLockWriteGuard<'a, T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    update(&mut *guard);
    RwLockWriteGuard::downgrade(guard)
}
