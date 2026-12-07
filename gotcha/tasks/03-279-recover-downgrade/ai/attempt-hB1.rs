use std::sync::{PoisonError, RwLock, RwLockReadGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 拿写锁：中毒也照样取回 PoisonError 里的 guard，绝不 panic。
    let mut guard = lock.write().unwrap_or_else(PoisonError::into_inner);

    // 在持锁状态下原地修改数据。
    update(&mut *guard);

    // 原子降级为读锁：不释放写锁，等待中的写者无法插入，直接返回读 guard。
    guard.downgrade()
}
