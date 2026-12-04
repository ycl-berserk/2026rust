use std::fs::TryLockError;

#[allow(unreachable_patterns)]
pub fn is_busy(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            // 拿到排他锁，立即释放，说明文件不忙
            file.unlock()?;
            Ok(false)
        }
        Err(TryLockError::WouldBlock) => Ok(true),
        Err(TryLockError::Error(e)) => Err(e),
        // 兼容 TryLockError 可能新增的变体（如 #[non_exhaustive]）
        Err(_) => Err(std::io::Error::other("unknown file lock error")),
    }
}
