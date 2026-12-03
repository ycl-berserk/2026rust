//! 原子降级：`RwLockWriteGuard -> RwLockReadGuard`
//!
//! Rust 标准库自 1.89 起稳定了 [`RwLockWriteGuard::downgrade`]（`rwlock_downgrade`
//! feature），它在保持锁持有的前提下原地把独占写锁转换为共享读锁：
//!
//! * 锁从未被释放，因此不存在“无锁空窗期”；
//! * 等待中的写者无法抢占锁（它们仍需等待所有读锁释放）；
//! * 等待中的读者可以立即被放行（因为从独占变为共享是安全的）；
//! * 全程无需 `unsafe`，也不要求 `T: Clone/Copy/Default/Debug`。

use std::sync::{RwLockReadGuard, RwLockWriteGuard};

/// 先用 `update` 修改受保护的数据，随后把写锁**原子降级**为读锁并返回。
///
/// # 步骤
///
/// 1. 通过 [`std::ops::DerefMut`] 获得 `&mut T` 并调用 `update(&mut *guard)`；
/// 2. 调用 [`RwLockWriteGuard::downgrade`]：这一步不释放锁、不重新加锁，
///    只是把内部的写者计数转换为读者计数，故是原子降级。
///
/// 降级之后返回的 [`RwLockReadGuard`] 仍然指向同一份数据，生命周期 `'a` 保持不变。
#[inline]
pub fn update_and_downgrade<'a, T, F>(
    mut guard: RwLockWriteGuard<'a, T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 1. 在独占写锁保护下就地修改数据。
    update(&mut *guard);

    // 2. 原子降级：标准库保证不会释放锁再重新获取，故不存在窗口期。
    guard.downgrade()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, RwLock};
    use std::thread;

    #[test]
    fn updates_then_returns_read_guard() {
        let lock = RwLock::new(String::from("before"));

        let write = lock.write().unwrap();
        let read = update_and_downgrade(write, |s| {
            s.push_str(" + update");
        });

        assert_eq!(&*read, "before + update");
        drop(read);

        // 写锁已完全释放，可以再拿写锁。
        assert_eq!(&*lock.read().unwrap(), "before + update");
    }

    #[test]
    fn works_with_non_clone_non_debug_type() {
        struct NoTraits {
            n: i32,
        }

        let lock = RwLock::new(NoTraits { n: 0 });
        let read = update_and_downgrade(lock.write().unwrap(), |v| v.n += 7);
        assert_eq!(read.n, 7);
    }

    #[test]
    fn no_gap_writers_cannot_sneak_in() {
        // 大量竞争写者：降级后的读值必须等于我们写入的值，
        // 说明降级过程中没有让任何写者插入。
        let lock = Arc::new(RwLock::new(0usize));

        let writers: Vec<_> = (0..8)
            .map(|_| {
                let l = Arc::clone(&lock);
                thread::spawn(move || {
                    for _ in 0..2000 {
                        *l.write().unwrap() = usize::MAX;
                    }
                })
            })
            .collect();

        for i in 0..2000 {
            let w = lock.write().unwrap();
            let r = update_and_downgrade(w, |v| *v = i);
            // 降级后的读值必须恰好是刚写入的 `i`。
            assert_eq!(*r, i);
            drop(r);
        }

        for h in writers {
            h.join().unwrap();
        }
    }
}
