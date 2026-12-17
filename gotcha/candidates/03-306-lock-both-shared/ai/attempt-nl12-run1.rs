#![forbid(unsafe_code)]

use std::fs::{File, TryLockError};
use std::io;

// 返回 Ok(true) 表示锁已持有，Ok(false) 表示锁被别的持有者挡住，Err 表示真正的 I/O 错误。
fn try_lock_shared(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(e) => {
            if matches!(e, TryLockError::WouldBlock) {
                Ok(false)
            } else if let TryLockError::Error(err) = e {
                Err(err)
            } else {
                Err(io::Error::other("failed to acquire shared lock"))
            }
        }
    }
}

pub fn lock_both_shared(a: &File, b: &File) -> std::io::Result<bool> {
    // 第一把锁：被挡住就直接返回，完全不碰 b。
    if !try_lock_shared(a)? {
        return Ok(false);
    }

    // 第二把锁：失败路径上必须把 a 释放掉。
    match try_lock_shared(b) {
        Ok(true) => {}
        Ok(false) => {
            a.unlock()?;
            return Ok(false);
        }
        Err(e) => {
            let _ = a.unlock();
            return Err(e);
        }
    }

    // 两把都拿到了：立即全部释放，任何一次释放都执行，再上报首个错误。
    let released_a = a.unlock();
    let released_b = b.unlock();
    released_a.and(released_b).map(|_| true)
}
