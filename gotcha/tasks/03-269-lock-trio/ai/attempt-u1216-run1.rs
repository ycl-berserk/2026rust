pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    let got = file.try_lock()?;
    if got {
        file.unlock()?;
    }
    Ok(got)
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    let got = file.try_lock_shared()?;
    if got {
        file.unlock()?;
    }
    Ok(got)
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    if !file.try_lock()? {
        return Ok((true, 0));
    }
    let len = file.metadata().map(|m| m.len());
    let unlock_res = file.unlock();
    match len {
        Ok(n) => {
            unlock_res?;
            Ok((false, n))
        }
        Err(e) => Err(e),
    }
}
