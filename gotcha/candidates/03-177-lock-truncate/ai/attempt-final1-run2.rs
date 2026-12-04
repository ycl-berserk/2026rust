use std::fs::{File, TryLockError};
use std::io;

pub fn try_truncate(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            // 已拿到排他锁：清空文件后释放锁，任一步失败都返回 Err。
            let truncated = file.set_len(0);
            let unlocked = file.unlock();
            truncated?;
            unlocked?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Err(io::Error::other("failed to acquire exclusive file lock")),
    }
}
