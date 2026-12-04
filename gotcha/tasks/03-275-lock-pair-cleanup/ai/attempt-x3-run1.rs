fn to_io_error(e: std::fs::TryLockError) -> std::io::Error {
    match e {
        std::fs::TryLockError::Error(inner) => inner,
        _ => std::io::Error::other("failed to acquire file lock"),
    }
}

pub fn lock_both(a: &std::fs::File, b: &std::fs::File) -> std::io::Result<bool> {
    match a.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => return Ok(false),
        Err(other) => return Err(to_io_error(other)),
    }

    match b.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => {
            a.unlock()?;
            return Ok(false);
        }
        Err(other) => {
            let lock_err = to_io_error(other);
            return match a.unlock() {
                Ok(()) => Err(lock_err),
                Err(unlock_err) => Err(unlock_err),
            };
        }
    }

    let released_b = b.unlock();
    let released_a = a.unlock();
    released_b.and(released_a).map(|_| true)
}
