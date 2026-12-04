use std::fs::TryLockError;

pub fn try_truncate(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(TryLockError::Error(err)) => return Err(err),
    }

    let truncated = file.set_len(0);
    let unlocked = file.unlock();

    if let Err(err) = truncated {
        return Err(err);
    }

    unlocked?;
    Ok(true)
}
