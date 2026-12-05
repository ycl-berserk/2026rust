use std::fs::TryLockResult;

fn probe(file: &std::fs::File, shared: bool) -> std::io::Result<bool> {
    let result = if shared {
        file.try_lock_shared()?
    } else {
        file.try_lock()?
    };

    if matches!(result, TryLockResult::WouldBlock) {
        return Ok(false);
    }

    file.unlock()?;
    Ok(true)
}

pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    probe(file, false)
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    probe(file, true)
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    if matches!(file.try_lock()?, TryLockResult::WouldBlock) {
        return Ok((true, 0));
    }

    let len = file.metadata().map(|metadata| metadata.len());
    file.unlock()?;
    Ok((false, len?))
}
