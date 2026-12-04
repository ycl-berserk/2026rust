pub fn is_busy_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    // Some(true) = 忙（排他锁被他人持有，try_lock 未能立即拿到）
    // Some(false) = 闲（拿到排他锁，随即解锁）
    if file.try_lock()? {
        file.unlock()?;
        Ok(Some(false))
    } else {
        Ok(Some(true))
    }
}
