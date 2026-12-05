use std::fs::File;
use std::io;

pub fn busy_and_len(file: &File) -> io::Result<(bool, u64)> {
    // try_lock 不阻塞：拿不到锁（被别的句柄/进程占着）时返回 Ok(false)。
    if !file.try_lock()? {
        return Ok((true, 0));
    }
    // 拿到锁后立刻释放。
    file.unlock()?;
    let len = file.metadata()?.len();
    Ok((false, len))
}
