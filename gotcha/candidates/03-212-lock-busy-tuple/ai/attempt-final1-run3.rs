use std::fs::{File, TryLockError};
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

// 返回 (是否忙, 观测时刻)：第二个元素是观测到该状态时的 UNIX 时间戳（纳秒）
pub fn is_busy_tuple(file: &File) -> io::Result<(bool, u64)> {
    let observed_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let observed_at = u64::try_from(observed_at).unwrap_or(u64::MAX);

    // try_lock 是非阻塞的：拿不到排他锁就立即返回 WouldBlock，不会挂起
    match file.try_lock() {
        Ok(()) => {
            // 已取得排他锁，立刻释放，报告“空闲”；解锁失败属其它错误，原样上抛
            file.unlock()?;
            Ok((false, observed_at))
        }
        // 被其它锁挡住：报告“忙”
        Err(TryLockError::WouldBlock) => Ok((true, observed_at)),
        // 其它错误（如平台不支持、IO 失败）原样返回
        Err(TryLockError::Error(e)) => Err(e),
    }
}
