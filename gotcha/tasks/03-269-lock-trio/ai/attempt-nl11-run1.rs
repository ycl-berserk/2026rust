use std::fs::TryLockError;

fn blocked(err: TryLockError) -> std::io::Result<bool> {
    match err {
        TryLockError::WouldBlock => Ok(true),
        TryLockError::Error(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(true),
        TryLockError::Error(e) => Err(e),
    }
}

pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(e) => blocked(e).map(|b| !b),
    }
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(e) => blocked(e).map(|b| !b),
    }
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            let len = file.metadata()?.len();
            Ok((false, len))
        }
        Err(e) => {
            if blocked(e)? {
                Ok((true, 0))
            } else {
                Err(std::io::Error::other("try_lock failed"))
            }
        }
    }
}
