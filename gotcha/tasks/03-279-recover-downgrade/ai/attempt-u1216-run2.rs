pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 中毒恢复：PoisonError::into_inner 取回其中的写锁 guard，
    // 锁已由本线程持有，数据仍可安全修改，不需要 panic。
    let mut write_guard = lock
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);

    // 在写锁保护下原地更新数据。
    update(&mut *write_guard);

    // 原子降级：写锁直接转成读锁，不释放锁、不重新加锁，
    // 降级是原子的，等待中的写者无法在此期间插入。
    write_guard.downgrade()
}
