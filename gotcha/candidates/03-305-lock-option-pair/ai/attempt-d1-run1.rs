pub fn exclusive_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(Some(true))
    } else {
        Ok(Some(false))
    }
}

pub fn shared_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    if file.try_lock_shared()? {
        file.unlock()?;
        Ok(Some(true))
    } else {
        Ok(Some(false))
    }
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
