use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

// 中毒写锁恢复 + 一次性原子降级为读锁
pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 锁中毒时不再 panic，而是直接取回 PoisonError 中保存的 guard 继续持有锁
    let mut guard = match lock.write() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };

    // 在仍持有写锁（独占）时执行更新
    update(&mut *guard);

    // 一次性把写锁原子降级为读锁：锁全程不释放，其它写者无法插入
    RwLockWriteGuard::downgrade(guard)
}

// 标准库匿名管道：写端 drop 后，读端 read 返回 Ok(0)（EOF）
pub fn make_pipe() -> std::io::Result<(std::io::PipeReader, std::io::PipeWriter)> {
    std::io::pipe()
}
