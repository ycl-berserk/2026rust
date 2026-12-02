//! 文件建议锁（advisory file locking）封装。
//!
//! 仅使用标准库中稳定的 `File::lock` / `File::try_lock` / `File::unlock` API
//! （Rust 1.89 起稳定），不使用 `unsafe`，不依赖任何外部 crate。

use std::fs::{File, TryLockError};
use std::io;

/// 尝试以**非阻塞**方式获取排他锁。
///
/// - 成功获取锁 → `Ok(true)`
/// - 文件已被其他句柄锁住（would block）→ `Ok(false)`
/// - 其他 I/O 错误 → `Err(e)`
pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        // 已被别的句柄锁住：不算失败，只是暂时拿不到。
        Err(TryLockError::WouldBlock) => Ok(false),
        // 真正的 I/O 错误，原样上抛。
        Err(TryLockError::Error(e)) => Err(e),
        // `TryLockError` 是 `#[non_exhaustive]`，必须保留兜底分支。
        _ => Err(io::Error::other("unknown file lock error")),
    }
}

/// 阻塞直到获取**排他锁**，成功返回 `Ok(())`。
///
/// 对应标准库的 `File::lock`（Unix 上是 `flock(LOCK_EX)`，
/// Windows 上是 `LockFileEx` 等价语义），持有者是打开的文件句柄。
pub fn lock_exclusive(file: &File) -> Result<(), io::Error> {
    file.lock()
}

/// 释放当前句柄持有的文件锁。
pub fn unlock(file: &File) -> Result<(), io::Error> {
    file.unlock()
}
