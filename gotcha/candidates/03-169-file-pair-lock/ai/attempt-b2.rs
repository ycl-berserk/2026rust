use std::fs::TryLockError;

pub fn lock_both(a: &std::fs::File, b: &std::fs::File) -> std::io::Result<bool> {
    // 第一步：对 a 尝试排他锁
    match a.try_lock() {
        Ok(()) => {}
        // a 被占用：不动任何锁，直接返回 false
        Err(TryLockError::WouldBlock) => return Ok(false),
        // 其它 IO 错误：此时没拿到 a，无需释放
        Err(TryLockError::Error(e)) => return Err(e),
    }

    // 第二步：对 b 尝试排他锁
    match b.try_lock() {
        // 两个锁都在手上，交给调用者负责解锁
        Ok(()) => Ok(true),
        // b 被占用：先释放 a，再返回 false，避免半锁定
        Err(TryLockError::WouldBlock) => {
            a.unlock()?;
            Ok(false)
        }
        // 其它 IO 错误：同样先释放 a，再返回 Err
        Err(TryLockError::Error(e)) => {
            a.unlock()?;
            Err(e)
        }
    }
}
