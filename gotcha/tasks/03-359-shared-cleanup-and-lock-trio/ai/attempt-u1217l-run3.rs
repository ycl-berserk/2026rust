use std::fs::File;
use std::fs::TryLockError;
use std::io;

#[allow(unreachable_patterns)]
fn lock_exclusive_nowait(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Err(io::Error::new(io::ErrorKind::Other, "unknown file lock error")),
    }
}

#[allow(unreachable_patterns)]
fn lock_shared_nowait(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Err(io::Error::new(io::ErrorKind::Other, "unknown file lock error")),
    }
}

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if !lock_shared_nowait(a)? {
        return Ok(false);
    }
    match lock_shared_nowait(b) {
        Ok(true) => {}
        Ok(false) => {
            a.unlock()?;
            return Ok(false);
        }
        Err(e) => {
            let _ = a.unlock();
            return Err(e);
        }
    }
    let first = a.unlock();
    let second = b.unlock();
    first?;
    second?;
    Ok(true)
}

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    if !lock_exclusive_nowait(file)? {
        return Ok(false);
    }
    file.unlock()?;
    Ok(true)
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    if !lock_shared_nowait(file)? {
        return Ok(false);
    }
    file.unlock()?;
    Ok(true)
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if !lock_exclusive_nowait(file)? {
        return Ok((true, 0));
    }
    let len = match file.metadata() {
        Ok(meta) => meta.len(),
        Err(e) => {
            let _ = file.unlock();
            return Err(e);
        }
    };
    file.unlock()?;
    Ok((false, len))
}
