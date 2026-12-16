use std::fs::TryLockError;
use std::io;

fn lock_error(err: TryLockError) -> io::Error {
    if let TryLockError::Error(e) = err {
        return e;
    }
    io::Error::other("unrecognized file lock error")
}

pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(err) => Err(lock_error(err)),
    }
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(err) => Err(lock_error(err)),
    }
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata().map(|meta| meta.len());
            file.unlock()?;
            Ok((false, len?))
        }
        Err(TryLockError::WouldBlock) => Ok((true, 0)),
        Err(err) => Err(lock_error(err)),
    }
}
