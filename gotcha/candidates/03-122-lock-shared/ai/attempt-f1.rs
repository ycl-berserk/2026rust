//! 共享锁 / 排他锁 —— 基于标准库 `std::fs::File` 的文件锁 API。
//!
//! 语义约定：
//! - 共享锁（读锁）：多个句柄可同时持有；存在共享锁时排他锁必须失败。
//! - 排他锁（写锁）：独占，被任何其它锁挡住。
//! - 锁与“句柄（打开的文件）”绑定，`unlock` 释放当前句柄持有的锁。
//!
//! 实现完全依赖 `File::lock*` / `File::try_lock*` / `File::unlock`，
//! 不使用 `unsafe`，也不依赖任何外部 crate。

#![forbid(unsafe_code)]

use std::fs::TryLockError;
use std::io;

/// 尝试获取共享锁（非阻塞）。
///
/// * 成功拿到锁：`Ok(true)`
/// * 被排他锁挡住：`Ok(false)`
/// * 其它错误：`Err(_)`
pub fn try_lock_shared(file: &std::fs::File) -> Result<bool, std::io::Error> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        // 标准库把“暂时拿不到锁”归类为 WouldBlock，而不是硬错误。
        Err(TryLockError::WouldBlock) => Ok(false),
        // 少数平台会把同样的情况以普通 `WouldBlock` 错误返回，
        // 这里同样按“被挡住”处理，保证语义一致。
        Err(TryLockError::Error(e)) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

/// 尝试获取排他锁（非阻塞）。
///
/// * 成功拿到锁：`Ok(true)`
/// * 被共享锁或排他锁挡住：`Ok(false)`
/// * 其它错误：`Err(_)`
pub fn try_lock_exclusive(file: &std::fs::File) -> Result<bool, std::io::Error> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

/// 阻塞地获取共享锁，直到成功为止。
///
/// 若等待过程被信号等打断（`ErrorKind::Interrupted`），则自动重试；
/// 其它错误原样返回。
pub fn lock_shared(file: &std::fs::File) -> Result<(), std::io::Error> {
    loop {
        match file.lock_shared() {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
}

/// 释放当前句柄持有的锁（共享锁或排他锁）。
pub fn unlock(file: &std::fs::File) -> Result<(), std::io::Error> {
    file.unlock()
}
