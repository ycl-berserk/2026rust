//! 原子“写 → 读”降级（写锁原子降级）。
//!
//! 标准库的 `RwLockWriteGuard::downgrade` 本身就是原子操作：
//! 它在**不释放写锁**的前提下把写守卫转换为读守卫，
//! 期间等待中的写者无法取得独占访问，也不存在任何无锁空窗期。

use std::sync::{RwLockReadGuard, RwLockWriteGuard};

/// 在持写锁的状态下执行 `update`，随后将写锁**原子降级**为读锁并返回。
///
/// # 过程
///
/// 1. `update(&mut *guard)`：通过 `DerefMut` 在独占写锁保护下原地修改数据；
/// 2. `RwLockWriteGuard::downgrade(guard)`：把写守卫原子地转换为读守卫
///    （标准库保证“不允许任何写者在降级过程中取得独占访问”），
///    锁在此期间始终持有，绝不经过“释放锁 + 重新加读锁”的竞态窗口。
///
/// `T` 无任何 trait 约束（不需要 `Clone`/`Copy`/`Default`/`Debug`）。
pub fn update_and_downgrade<'a, T, F>(
    mut guard: RwLockWriteGuard<'a, T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 1. 仍在写锁的独占保护下修改数据。
    update(&mut *guard);

    // 2. 原子降级：写锁直接转为读锁，全程锁不释放。
    guard.downgrade()
}
