//! 读写锁：写锁 → 读锁的原子降级。
//!
//! `std::sync::RwLockWriteGuard::downgrade`（Rust 1.92 起由标准库提供）把一个
//! 写守卫原子地改写为读守卫，**整个过程中锁不会被释放**：锁的持有状态在内部
//! 的状态字中由"独占写"直接翻转为"共享读"，中间不存在无锁空窗期，因此等在
//! 后面的写者没有任何机会插入进来修改数据。
//!
//! 由于 `downgrade` 本身就是安全 API，整段实现不需要 `unsafe`，也不对 `T`
//! 提出 `Clone` / `Copy` / `Default` / `Debug` 之类的约束。

use std::sync::{RwLockReadGuard, RwLockWriteGuard};

/// 先用 `update` 修改受保护的数据，再把写锁原子降级为读锁并返回。
///
/// # 原子性说明
///
/// * 第 1 步在仍持独占写锁的情况下完成修改；
/// * 第 2 步 `downgrade` 不会 drop 写守卫再重新 `read()`，而是由标准库在
///   同一次状态切换中把"独占"降为"共享"，因此：
///     - 不存在锁被释放再获取的窗口；
///     - 其它写者无法趁机抢到锁并改写数据；
///     - 降级后数据的可见性与降级前完全一致。
///
/// # 约束
///
/// `T` 不需要实现任何 trait。
pub fn update_and_downgrade<'a, T, F>(
    mut guard: RwLockWriteGuard<'a, T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 1. 在独占写锁下完成修改。
    update(&mut *guard);

    // 2. 原子降级为读锁（等价于 `guard.downgrade()`，写成 UFCS 形式以兼容
    //    `downgrade(this: Self)` / `downgrade(self)` 两种声明）。
    RwLockWriteGuard::downgrade(guard)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, RwLock};

    /// 一个既不是 Clone/Copy，也没有 Default/Debug 的类型。
    struct NoTraits {
        value: i32,
    }

    #[test]
    fn updates_then_reads_back() {
        let lock = Arc::new(RwLock::new(NoTraits { value: 1 }));

        let write_guard = lock.write().unwrap();
        let read_guard = update_and_downgrade(write_guard, |d| d.value += 41);

        assert_eq!(read_guard.value, 42);
        // 降级后仍持有读锁：写锁此刻不可获得。
        assert!(lock.try_write().is_err());
        drop(read_guard);
        assert!(lock.try_write().is_ok());
    }

    #[test]
    fn downgrade_keeps_other_writers_out() {
        use std::sync::mpsc::channel;
        use std::thread;

        let lock = Arc::new(RwLock::new(NoTraits { value: 0 }));
        let (tx, rx) = channel();

        let writer = {
            let lock = Arc::clone(&lock);
            thread::spawn(move || {
                let mut guard = lock.write().unwrap();
                guard.value += 1;
                let read = RwLockWriteGuard::downgrade(guard);
                // 告诉主线程：降级已完成，此时仍持有读锁。
                let _ = tx.send(read.value);
                // 持有读锁直到主线程尝试写入之后。
                std::thread::sleep(std::time::Duration::from_millis(50));
                drop(read);
            })
        };

        assert_eq!(rx.recv().unwrap(), 1);
        // 降级后的读锁仍在，任何写者都不得插入。
        assert!(lock.try_write().is_err());
        writer.join().unwrap();
        assert_eq!(lock.try_read().unwrap().value, 1);
    }
}
