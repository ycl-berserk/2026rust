//! 共享锁（shared lock）与排他锁（exclusive lock）。
//!
//! 全部基于标准库 `std::fs::File` 的文件锁 API：
//! `try_lock` / `try_lock_shared` / `lock_shared` / `unlock`。
//! 不使用 `unsafe`，不依赖任何外部 crate。
//!
//! 语义约定：
//! - 共享锁：多个句柄可同时持有；持有期间任何排他锁请求都会失败。
//! - 排他锁：与所有其它锁（共享或排他）互斥。
//! - 锁与打开的句柄（open file description）绑定，`unlock` 释放当前句柄持有的锁。

use std::fs::{File, TryLockError};
use std::io;

/// 把标准库 `try_lock*` 的返回值翻译成题意要求的形式：
///
/// * `Ok(true)`  —— 成功拿到锁；
/// * `Ok(false)` —— 被其它锁挡住（`TryLockError::WouldBlock`）；
/// * `Err(..)`   —— 真正的 I/O / 平台错误。
///
/// `TryLockError` 在不同标准库版本上可能是 `#[non_exhaustive]` 的，
/// 因此这里保留兜底分支；若某版本中该分支不可达，`allow` 压掉告警。
#[allow(unreachable_patterns)]
fn classify(res: Result<(), TryLockError>) -> Result<bool, io::Error> {
    match res {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(err)) => Err(err),
        Err(other) => Err(io::Error::other(format!("file lock failed: {other:?}"))),
    }
}

/// 尝试获取共享锁（不阻塞）。
///
/// * 拿到共享锁 → `Ok(true)`（其它句柄仍可同时持有共享锁）；
/// * 被排他锁挡住 → `Ok(false)`；
/// * 其它错误 → `Err`。
pub fn try_lock_shared(file: &File) -> Result<bool, std::io::Error> {
    classify(file.try_lock_shared())
}

/// 尝试获取排他锁（不阻塞）。
///
/// * 拿到排他锁 → `Ok(true)`；
/// * 被任何锁（共享锁或其它排他锁）挡住 → `Ok(false)`；
/// * 其它错误 → `Err`。
pub fn try_lock_exclusive(file: &File) -> Result<bool, std::io::Error> {
    classify(file.try_lock())
}

/// 阻塞地获取共享锁，直到成功为止。
///
/// 若已有排他锁存在则等待；若已有共享锁存在则立即成功。
pub fn lock_shared(file: &File) -> Result<(), std::io::Error> {
    file.lock_shared()
}

/// 释放当前句柄持有的锁（共享锁或排他锁均可）。
pub fn unlock(file: &File) -> Result<(), std::io::Error> {
    file.unlock()
}
