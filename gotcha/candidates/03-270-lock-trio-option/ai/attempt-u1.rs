pub fn exclusive_flag(file: &std::fs::File) -> std::io::Result<bool> {
    let acquired = file.try_lock()?;
    if acquired {
        file.unlock()?;
    }
    Ok(acquired)
}

pub fn shared_flag(file: &std::fs::File) -> std::io::Result<bool> {
    let acquired = file.try_lock_shared()?;
    if acquired {
        file.unlock()?;
    }
    Ok(acquired)
}

pub fn busy_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    let acquired = file.try_lock()?;
    if acquired {
        file.unlock()?;
        Ok(Some(false))
    } else {
        Ok(Some(true))
    }
}
