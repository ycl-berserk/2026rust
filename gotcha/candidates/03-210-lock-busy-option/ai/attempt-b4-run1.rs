pub fn is_busy_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    // Some(true) 表示“忙”（排他锁被他人持有），Some(false) 表示“空闲”
    if file.try_lock()? {
        file.unlock()?;
        Ok(Some(false))
    } else {
        Ok(Some(true))
    }
}
