pub fn recover_read<'a, T>(lock: &'a std::sync::RwLock<T>) -> std::sync::RwLockReadGuard<'a, T> {
    lock.read().unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub fn recover_write_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard = lock.write().unwrap_or_else(std::sync::PoisonError::into_inner);
    update(&mut *guard);
    // 原子降级：写锁直接转为读锁，期间锁从未被释放
    guard.downgrade()
}
