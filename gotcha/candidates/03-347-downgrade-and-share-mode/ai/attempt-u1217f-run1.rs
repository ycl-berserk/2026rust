#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;

#[cfg(windows)]
pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 中毒时用 PoisonError 里的 guard 恢复，绝不 unwrap / panic。
    let mut guard = match lock.write() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    update(&mut *guard);

    // 原子降级：关联函数 RwLockWriteGuard::downgrade(this)，不是 guard.downgrade()。
    std::sync::RwLockWriteGuard::downgrade(guard)
}

#[cfg(windows)]
pub fn open_exclusive(path: &std::path::Path) -> std::io::Result<std::fs::File> {
    // share_mode(0) == FILE_SHARE_NONE：
    // 本句柄存活期间，任何请求读或写访问的 CreateFile（File::open、
    // OpenOptions::new().write(true).open 等）都会因共享冲突而失败。
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .share_mode(0)
        .open(path)
}
