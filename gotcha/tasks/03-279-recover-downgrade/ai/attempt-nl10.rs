pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard = match lock.write() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    update(&mut *guard);

    guard.downgrade()
}
