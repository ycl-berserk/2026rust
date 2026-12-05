use std::fs::TryLockError;

fn is_blocked(e: &TryLockError) -> bool {
    matches!(e, TryLockError::WouldBlock)
}

fn into_io(e: TryLockError) -> std::io::Error {
    if let TryLockError::Error(err) = e {
        err
    } else {
        std::io::Error::other("unknown file lock error")
    }
}

pub fn exclusive_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(Some(true))
        }
        Err(e) => {
            if is_blocked(&e) {
                Ok(Some(false))
            } else {
                Err(into_io(e))
            }
        }
    }
}

pub fn shared_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    match file.try_lock_shared() {
        Ok(()) => {
            file.unlock()?;
            Ok(Some(true))
        }
        Err(e) => {
            if is_blocked(&e) {
                Ok(Some(false))
            } else {
                Err(into_io(e))
            }
        }
    }
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok((false, file.metadata()?.len()))
        }
        Err(e) => {
            if is_blocked(&e) {
                Ok((true, 0))
            } else {
                Err(into_io(e))
            }
        }
    }
}
