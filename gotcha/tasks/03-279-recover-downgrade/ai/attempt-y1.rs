pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 无论是否中毒都拿到写锁：中毒时从 PoisonError 中取回 guard，而不是 panic。
    let mut write_guard = match lock.write() {
        Ok(guard) => guard,
        Err(poison) => poison.into_inner(),
    };

    // 在持写锁期间修改数据。
    update(&mut *write_guard);

    // 原子降级为读锁：降级全程持锁，等待中的写者无法插入；不会先释放再重新加锁。
    write_guard.downgrade()
}
