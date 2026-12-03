//! 共享锁 / 排他锁：基于标准库 `File` 的锁 API（`lock` / `lock_shared` /
//! `try_lock` / `try_lock_shared` / `unlock`）的薄封装。
//!
//! 语义约定：
//! - `Ok(true)`  表示成功拿到锁；
//! - `Ok(false)` 表示锁被其它句柄/进程占用（would-block），不是错误；
//! - 其它情况返回 `Err`。
//!
//! 这些都是 advisory（建议性）锁，由操作系统实现（Unix 为 `flock`，
//! Windows 为 `LockFileEx`），同一进程内多个句柄也会按互斥/共享规则竞争。

/// 尝试获取共享（读）锁。
///
/// - 成功拿到共享锁返回 `Ok(true)`；
/// - 若存在排他锁挡住，返回 `Ok(false)`；
/// - 其它错误返回 `Err`。
pub fn try_lock_shared(file: &std::fs::File) -> Result<bool, std::io::Error> {
    // std 的 `try_lock_shared` 正好返回 `Result<bool>`：竞争失败即 `Ok(false)`。
    file.try_lock_shared()
}

/// 尝试获取排他（写）锁。
///
/// - 成功拿到排他锁返回 `Ok(true)`；
/// - 被任何共享锁或排他锁挡住时返回 `Ok(false)`；
/// - 其它错误返回 `Err`。
pub fn try_lock_exclusive(file: &std::fs::File) -> Result<bool, std::io::Error> {
    // std 的 `try_lock` 即“排他锁的非阻塞版本”。
    file.try_lock()
}

/// 阻塞获取共享（读）锁，直到拿到为止。
///
/// 与其它句柄持有的共享锁兼容；会被排他锁阻塞。
pub fn lock_shared(file: &std::fs::File) -> Result<(), std::io::Error> {
    file.lock_shared()
}

/// 释放由当前句柄（`File`）持有的锁。
pub fn unlock(file: &std::fs::File) -> Result<(), std::io::Error> {
    file.unlock()
}
