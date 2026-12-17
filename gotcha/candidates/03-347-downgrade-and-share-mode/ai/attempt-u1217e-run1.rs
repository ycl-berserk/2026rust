use std::sync::{RwLock, RwLockReadGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 中毒时不 unwrap() panic，直接取回 PoisonError 里的写守卫继续工作
    let mut write_guard = match lock.write() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    update(&mut *write_guard);

    // 降级：std 稳定版没有 guard.downgrade()（未稳定，且题目禁用），
    // 只能经由锁自身的读接口完成写锁 -> 读锁的转换
    drop(write_guard);
    match lock.read() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

#[cfg(windows)]
pub fn open_exclusive(path: &std::path::Path) -> std::io::Result<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;

    // share_mode(0) 即 FILE_SHARE_NONE：本句柄存活期间，其它任何打开都会
    // 因 ERROR_SHARING_VIOLATION 失败；drop 后立即恢复正常
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .share_mode(0u32)
        .open(path)
}
