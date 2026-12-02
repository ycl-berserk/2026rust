//! 组合题：多个独立部分，必须全部满足。


// ===== part 1: 03-122-lock-shared =====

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


// ===== part 2: 03-121-io-errorkind =====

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


// ===== part 3: 03-126-path-added-ext =====

// 1.91 的 `Path::with_added_extension`：追加而不是替换。

use std::path::{Path, PathBuf};

pub fn with_added_ext(path: &Path, ext: &str) -> PathBuf {
    path.with_added_extension(ext)
}
