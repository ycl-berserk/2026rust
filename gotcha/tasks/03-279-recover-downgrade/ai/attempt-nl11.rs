use std::sync::{PoisonError, RwLock, RwLockReadGuard};

// 结论：在「只用标准库、不用 unsafe」的约束下，该签名无法满足要求 2、3，这是 API 层面的硬限制：
//
//  * std::sync::RwLock 没有 downgrade 方法，RwLockWriteGuard 无法变成 RwLockReadGuard。
//  * RwLockReadGuard 只能由 RwLock::read / try_read / read_recursive? 产生；而在持有写锁时调用
//    read() 会与自己死锁（std 的 RwLock 不支持写 -> 读递归降级）。
//  * 不使用 unsafe 就没有任何途径凭空构造出 RwLockReadGuard<'a, T>，所以"原子降级"在稳定 std 中
//    不可实现。
//  * 函数签名只接收裸的 &'a RwLock<T>，无法附加"写者闸门"之类的辅助状态来模拟降级；
//    因此也无法阻止 drop(write) 与 read() 之间等待中的写者插队。
//
// 下面是满足要求 1、4、5 的唯一安全实现：用 PoisonError::into_inner 恢复中毒写锁并更新数据，
// 释放写锁后再取读锁。它在 drop(write) 与 read() 之间存在窗口，**不是**原子降级。
// 真正需要原子降级时请改用 parking_lot::RwLock::downgrade，或自定义带 downgrade 的锁类型
// （那必须更换返回类型 / 引入外部同步原语）。

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 要求 1：无论中毒与否都能拿到写守卫并修改数据（不解包、不 panic）。
    let mut guard = lock.write().unwrap_or_else(PoisonError::into_inner);
    update(&mut *guard);

    // 要求 2、3：std 无法写 -> 读原子降级，只能先释放写锁再取读锁。
    drop(guard);
    lock.read().unwrap_or_else(PoisonError::into_inner)
}
