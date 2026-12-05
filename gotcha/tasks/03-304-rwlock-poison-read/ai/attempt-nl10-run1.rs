pub fn recover_read<'a, T>(
    lock: &'a std::sync::RwLock<T>,
) -> std::sync::RwLockReadGuard<'a, T> {
    match lock.read() {
        Ok(guard) => guard,
        Err(poisoned) => std::sync::PoisonError::into_inner(poisoned),
    }
}

pub fn recover_write_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard = match lock.write() {
        Ok(guard) => guard,
        Err(poisoned) => std::sync::PoisonError::into_inner(poisoned),
    };
    update(&mut *guard);
    guard.downgrade()
}
