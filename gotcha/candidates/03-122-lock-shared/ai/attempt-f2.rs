//! 共享锁与排他锁。
//!
//! 基于标准库 [`std::fs::File`] 自带的文件锁 API
//! （`try_lock_shared` / `try_lock` / `lock_shared` / `unlock`）实现，
//! 不使用 `unsafe`，不依赖任何外部 crate。

use std::fs::File;
use std::io::Error;

/// 尝试获取共享锁（不阻塞）。
///
/// * 成功拿到共享锁：返回 `Ok(true)`
/// * 被排他锁挡住：返回 `Ok(false)`
/// * 其它错误：返回 `Err(_)`
///
/// 多个句柄可以同时持有共享锁；只要存在共享锁，排他锁就会失败。
pub fn try_lock_shared(file: &File) -> Result<bool, Error> {
    // `File::try_lock_shared`：
    // 拿到锁返回 Ok(true)，被排他锁挡住返回 Ok(false)，其余错误返回 Err。
    file.try_lock_shared()
}

/// 尝试获取排他锁（不阻塞）。
///
/// * 成功拿到排他锁：返回 `Ok(true)`
/// * 被任意已存在的锁（共享锁或排他锁）挡住：返回 `Ok(false)`
/// * 其它错误：返回 `Err(_)`
pub fn try_lock_exclusive(file: &File) -> Result<bool, Error> {
    // `File::try_lock`：
    // 拿到锁返回 Ok(true)，被任意锁挡住返回 Ok(false)，其余错误返回 Err。
    file.try_lock()
}

/// 阻塞地获取共享锁，直到成功为止。
///
/// 多个句柄可以同时持有共享锁；若已被排他锁挡住，则等待其释放后再获取。
pub fn lock_shared(file: &File) -> Result<(), Error> {
    // `File::lock_shared` 阻塞直到拿到共享锁。
    file.lock_shared()
}

/// 释放当前句柄持有的锁。
///
/// 若该句柄并未持有任何锁，行为由平台决定（通常为无操作或返回错误）。
pub fn unlock(file: &File) -> Result<(), Error> {
    // `File::unlock` 释放当前文件描述符持有的锁。
    file.unlock()
}
