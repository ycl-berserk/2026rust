//! 读写锁写锁原子降级：在持锁状态内完成修改，并把写锁原子降级为读锁。
//!
//! 实现依赖 `std::sync::RwLockWriteGuard::downgrade`（Rust 1.92 稳定），
//! 该 API 在锁内部把「独占」状态切换为「共享」状态，全程不释放锁：
//! 因此在 `update` 执行完毕到返回读锁之间不存在无锁空窗期，
//! 等待中的其它写者无法趁机抢占并篡改数据。

use std::sync::{RwLockReadGuard, RwLockWriteGuard};

/// 在持写锁的情况下修改受保护数据，并把写锁**原子降级**为读锁返回。
///
/// * 不使用 `unsafe`；
/// * 不释放锁再重新加读锁（`downgrade` 为单次原子状态转换）；
/// * `T` 不需要任何 trait 约束（无需 `Clone`/`Copy`/`Default`/`Debug`）；
/// * 更新若 panic，写锁会正常解锁（沿用 `std::sync::RwLock` 的中毒语义）。
pub fn update_and_downgrade<'a, T, F>(
    mut guard: RwLockWriteGuard<'a, T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 1. 仍然持有独占写锁，就地修改受保护数据。
    update(&mut *guard);

    // 2. 原子降级：写锁 -> 读锁，中间不经过“解锁 -> 再加读锁”的过程，
    //    保证没有任何写者可以插入到两步之间。
    //    注：与 `RwLockWriteGuard::map` 一致，采用关联函数形式传入 guard，
    //    以兼容 `orig: Self` 参数签名。
    RwLockWriteGuard::downgrade(guard)
}
