pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    if file.try_lock_shared()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    if !file.try_lock()? {
        return Ok((true, 0));
    }
    let len = file.metadata().map(|meta| meta.len());
    file.unlock()?;
    Ok((false, len?))
}
