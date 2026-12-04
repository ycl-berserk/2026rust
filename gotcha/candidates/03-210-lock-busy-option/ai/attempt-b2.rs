// 尝试以非阻塞方式获取排他锁：
//   - `try_lock()` 返回 `Ok(true)`  表示锁已获得 -> 立即解锁，返回"空闲" `Some(false)`
//   - `try_lock()` 返回 `Ok(false)` 表示锁被占用 -> 不阻塞，返回"忙"   `Some(true)`
//   - 其它情况一律 `Err`
pub fn is_busy_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    if file.try_lock()? {
        // 拿到锁后立即释放，绝不长期持有
        file.unlock()?;
        Ok(Some(false))
    } else {
        Ok(Some(true))
    }
}
