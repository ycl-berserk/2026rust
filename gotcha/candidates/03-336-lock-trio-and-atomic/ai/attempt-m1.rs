use std::fs::{File, TryLockError};
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};

#[allow(unreachable_patterns)]
fn try_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Err(io::Error::new(io::ErrorKind::Other, "unexpected file lock error")),
    }
}

#[allow(unreachable_patterns)]
fn try_shared(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Err(io::Error::new(io::ErrorKind::Other, "unexpected file lock error")),
    }
}

fn release(file: &File) {
    let _ = file.unlock();
}

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    let acquired = try_exclusive(file)?;
    if acquired {
        release(file);
    }
    Ok(acquired)
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    let acquired = try_shared(file)?;
    if acquired {
        release(file);
    }
    Ok(acquired)
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if try_exclusive(file)? {
        let len = file.metadata().map(|m| m.len());
        release(file);
        Ok((false, len?))
    } else {
        Ok((true, 0))
    }
}

pub fn try_update(
    atom: &AtomicUsize,
    mut f: impl FnMut(usize) -> Option<usize>,
) -> Result<usize, usize> {
    let mut current = atom.load(Ordering::SeqCst);
    loop {
        match f(current) {
            Some(next) => match atom.compare_exchange(current, next, Ordering::SeqCst, Ordering::SeqCst) {
                Ok(previous) => return Ok(previous),
                Err(previous) => current = previous,
            },
            None => return Err(current),
        }
    }
}
