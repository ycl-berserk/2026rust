//! 组合题：多个独立部分，必须全部满足。


// ===== part 1: gotcha/tasks/03-122-lock-shared =====

// 1.89 的共享锁 / 排他锁；`try_lock*` 失败用 `TryLockError`。

use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_shared(file: &File) -> Result<bool, io::Error> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn lock_shared(file: &File) -> Result<(), io::Error> {
    file.lock_shared()
}

pub fn unlock(file: &File) -> Result<(), io::Error> {
    file.unlock()
}


// ===== part 2: gotcha/tasks/03-124-owned-noop-waker =====

// `Waker::noop()` 返回 `&'static Waker`，题目要 owned，所以要 clone。

use std::task::Waker;

pub fn noop_waker() -> Waker {
    Waker::noop().clone()
}


// ===== part 3: gotcha/tasks/03-121-io-errorkind =====

// 1.85 给 `io::ErrorKind` 增加了 `CrossesDevices` 和 `QuotaExceeded`。

use std::io::{Error, ErrorKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    WouldBlock,
    CrossesDevices,
    QuotaExceeded,
    Other,
}

pub fn classify(error: &Error) -> Kind {
    match error.kind() {
        ErrorKind::WouldBlock => Kind::WouldBlock,
        ErrorKind::CrossesDevices => Kind::CrossesDevices,
        ErrorKind::QuotaExceeded => Kind::QuotaExceeded,
        _ => Kind::Other,
    }
}
