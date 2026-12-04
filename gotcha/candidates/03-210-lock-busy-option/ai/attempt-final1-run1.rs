use std::fs::{File, TryLockError};
use std::io;

// Some(true)  = 忙（排他锁被其它进程持有）
// Some(false) = 空闲（成功拿到锁后已立即解锁）
// Err(_)      = 其它 I/O 错误

pub fn is_busy_option(file: &File) -> io::Result<Option<bool>> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(Some(false))
        }
        Err(TryLockError::Error(e)) => Err(e),
        // TryLockError::WouldBlock：非阻塞尝试被挡住，说明文件正忙
        Err(_) => Ok(Some(true)),
    }
}
