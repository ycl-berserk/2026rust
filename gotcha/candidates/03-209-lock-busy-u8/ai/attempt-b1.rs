// 忙 = 1，空闲 = 0
use std::fs::TryLockError;
use std::io;

pub fn is_busy_code(file: &std::fs::File) -> std::io::Result<u8> {
    match file.try_lock() {
        Ok(()) => {
            // 拿到排他锁后立即解锁，报告空闲
            file.unlock()?;
            Ok(0)
        }
        Err(err) => {
            if let TryLockError::WouldBlock = err {
                // 已被别的持锁者挡住：忙（不阻塞）
                Ok(1)
            } else if let TryLockError::Error(e) = err {
                Err(e)
            } else {
                Err(io::Error::other("unknown try_lock error"))
            }
        }
    }
}
