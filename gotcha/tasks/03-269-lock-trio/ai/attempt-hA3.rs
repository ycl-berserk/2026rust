pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    let locked = file.try_lock()?;
    if locked {
        file.unlock()?;
    }
    Ok(locked)
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    let locked = file.try_lock_shared()?;
    if locked {
        file.unlock()?;
    }
    Ok(locked)
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    if file.try_lock()? {
        file.unlock()?;
        let len = file.metadata()?.len();
        Ok((false, len))
    } else {
        Ok((true, 0))
    }
}
