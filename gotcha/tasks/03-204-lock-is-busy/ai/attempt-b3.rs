pub fn is_busy(file: &std::fs::File) -> std::io::Result<bool> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(false)
    } else {
        Ok(true)
    }
}
