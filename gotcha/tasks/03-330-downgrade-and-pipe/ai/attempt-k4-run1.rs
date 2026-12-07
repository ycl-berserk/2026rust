pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard = lock.write().unwrap_or_else(|e| e.into_inner());
    update(&mut *guard);
    std::sync::RwLockWriteGuard::downgrade(guard)
}

pub fn make_pipe() -> std::io::Result<(std::io::PipeReader, std::io::PipeWriter)> {
    std::io::pipe()
}
