pub fn is_busy_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    // Some(true) = 忙（排他锁被占用），Some(false) = 空闲
    if file.try_lock()? {
        file.unlock()?;
        Ok(Some(false))
    } else {
        Ok(Some(true))
    }
}
