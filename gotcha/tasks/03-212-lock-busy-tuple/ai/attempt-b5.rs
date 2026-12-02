use std::fs::{File, TryLockError};
use std::io;

// 返回 (是否忙, 文件长度字节数)：
//   (true,  len) 表示锁被别人占着（忙）
//   (false, len) 表示锁拿到了、随即释放（空闲）
// len 为检查时的文件大小；其它任何错误一律返回 Err。
pub fn is_busy_tuple(file: &File) -> io::Result<(bool, u64)> {
    // 先取元数据，保证无论锁状态如何，返回的长度都是同一口径
    let len = file.metadata()?.len();

    match file.try_lock() {
        // 拿到排他锁：立刻释放，报告“空闲”
        Ok(()) => {
            file.unlock()?;
            Ok((false, len))
        }
        // 非阻塞地发现已被占：报告“忙”
        Err(TryLockError::WouldBlock) => Ok((true, len)),
        // 其它错误原样上抛
        Err(TryLockError::Error(e)) => Err(e),
    }
}
