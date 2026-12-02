//! 组合题：三个独立部分
//!
//! 1. `03-122-lock-shared`  —— 文件的共享锁 / 排他锁
//! 2. `03-124-owned-noop-waker` —— 拥有所有权的 no-op `Waker`
//! 3. `03-119-const-typeid` —— const 上下文里的 `TypeId`

use std::any::TypeId;
use std::fs::{File, TryLockError};
use std::io;
use std::sync::Arc;
use std::task::{Wake, Waker};

// ---------------------------------------------------------------------------
// 第 1 部分：共享锁与排他锁
// ---------------------------------------------------------------------------

/// 尝试获取共享锁。
///
/// 成功拿到锁返回 `Ok(true)`；被排他锁挡住返回 `Ok(false)`；其它错误返回 `Err`。
pub fn try_lock_shared(file: &File) -> Result<bool, io::Error> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

/// 尝试获取排他锁。
///
/// 成功拿到锁返回 `Ok(true)`；被任何锁挡住返回 `Ok(false)`；其它错误返回 `Err`。
pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

/// 阻塞直到拿到共享锁。
pub fn lock_shared(file: &File) -> Result<(), io::Error> {
    file.lock_shared()
}

/// 释放当前句柄持有的锁。
pub fn unlock(file: &File) -> Result<(), io::Error> {
    file.unlock()
}

// ---------------------------------------------------------------------------
// 第 2 部分：拥有所有权的 no-op Waker
// ---------------------------------------------------------------------------

/// 一个 `Wake` 实现，`wake` / `wake_by_ref` 都是空操作。
struct NoopWake;

impl Wake for NoopWake {
    fn wake(self: Arc<Self>) {
        // no-op
    }

    fn wake_by_ref(self: &Arc<Self>) {
        // no-op
    }
}

/// 返回一个拥有所有权的 `Waker`，被唤醒时什么都不做。
///
/// 可以 `clone()`，`clone` 出来的副本同样是 no-op 的。
pub fn noop_waker() -> Waker {
    Waker::from(Arc::new(NoopWake))
}

// ---------------------------------------------------------------------------
// 第 3 部分：const 上下文里的 TypeId
// ---------------------------------------------------------------------------

/// 返回 `T` 的标准库 `TypeId`，可在 `const` 上下文中调用。
pub const fn type_id_of<T: 'static>() -> TypeId {
    TypeId::of::<T>()
}

/// 当且仅当 `T` 与 `U` 是同一个类型时返回 `true`。
pub fn same_type<T: 'static, U: 'static>() -> bool {
    type_id_of::<T>() == type_id_of::<U>()
}
