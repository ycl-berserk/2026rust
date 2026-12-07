use std::fs::TryLockError;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};

fn lock_probe(res: Result<(), TryLockError>) -> io::Result<bool> {
    match res {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
        #[allow(unreachable_patterns)]
        Err(_) => Err(io::Error::other("unknown file lock error")),
    }
}

pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    let got = lock_probe(file.try_lock())?;
    if got {
        file.unlock()?;
    }
    Ok(got)
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    let got = lock_probe(file.try_lock_shared())?;
    if got {
        file.unlock()?;
    }
    Ok(got)
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata().map(|m| m.len());
            let unlocked = file.unlock();
            let len = len?;
            unlocked?;
            Ok((false, len))
        }
        Err(TryLockError::WouldBlock) => Ok((true, 0)),
        Err(TryLockError::Error(e)) => Err(e),
        #[allow(unreachable_patterns)]
        Err(_) => Err(io::Error::other("unknown file lock error")),
    }
}

pub fn try_update(
    atom: &AtomicUsize,
    mut f: impl FnMut(usize) -> Option<usize>,
) -> Result<usize, usize> {
    let mut cur = atom.load(Ordering::SeqCst);
    loop {
        match f(cur) {
            Some(next) => match atom.compare_exchange(cur, next, Ordering::SeqCst, Ordering::SeqCst) {
                Ok(prev) => return Ok(prev),
                Err(prev) => cur = prev,
            },
            None => return Err(cur),
        }
    }
}
