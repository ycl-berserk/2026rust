pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    if !file.try_lock()? {
        return Ok(false);
    }
    file.unlock()?;
    Ok(true)
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    if !file.try_lock_shared()? {
        return Ok(false);
    }
    file.unlock()?;
    Ok(true)
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    if !file.try_lock()? {
        return Ok((true, 0));
    }
    file.unlock()?;
    Ok((false, file.metadata()?.len()))
}
