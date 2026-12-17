pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 中毒时不能 unwrap()（会 panic），用关联函数 PoisonError::into_inner 取回 guard 恢复
    let mut writer = match lock.write() {
        Ok(guard) => guard,
        Err(poisoned) => std::sync::PoisonError::into_inner(poisoned),
    };

    update(&mut *writer);

    // 降级说明：稳定版 std 没有原子降级 API，`RwLockWriteGuard::downgrade` 至今仍是
    // nightly（#![feature(rwlock_downgrade)]，写作 RwLockWriteGuard::downgrade(writer)），
    // 而本题禁止 unsafe 与第三方库；严格意义上的“原子降级”在安全 std 内无法实现，
    // 这里能做到的极限是先释放写锁、再立刻取读锁，中间不留任何用户代码。
    drop(writer);

    // 中毒标志不会自动清除，读锁这里同样要用 PoisonError::into_inner 恢复
    match lock.read() {
        Ok(guard) => guard,
        Err(poisoned) => std::sync::PoisonError::into_inner(poisoned),
    }
}

#[cfg(windows)]
pub fn open_exclusive(path: &std::path::Path) -> std::io::Result<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;

    // share_mode(0) == FILE_SHARE_NONE：本句柄不共享任何访问，
    // 句柄存活期间其它 File::open / OpenOptions::new().write(true).open 都会
    // 撞上 ERROR_SHARING_VIOLATION；drop 后共享限制随之消失，恢复正常。
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .share_mode(0u32)
        .open(path)
}

#[cfg(not(windows))]
pub fn open_exclusive(_path: &std::path::Path) -> std::io::Result<std::fs::File> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "open_exclusive is only implemented on Windows",
    ))
}
