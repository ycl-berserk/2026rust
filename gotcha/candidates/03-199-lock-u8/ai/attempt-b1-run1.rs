pub fn try_lock_code(file: &std::fs::File) -> std::io::Result<u8> {
    let acquired = file.try_lock()?;
    if acquired {
        file.unlock()?;
        Ok(1)
    } else {
        Ok(0)
    }
}
