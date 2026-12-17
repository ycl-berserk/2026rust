use std::fs::File;
use std::io;
use std::sync::{PoisonError, RwLock, RwLockReadGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // Poison recovery: reuse the guard stored inside PoisonError instead of panicking.
    let mut guard = lock.write().unwrap_or_else(PoisonError::into_inner);
    update(&mut *guard);
    // Downgrade: std offers no `guard.downgrade()`, so the write guard is released and the
    // read guard is taken through the associated function `RwLock::read`.
    drop(guard);
    RwLock::read(lock).unwrap_or_else(PoisonError::into_inner)
}

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    // First file: busy => nothing held yet.
    if !a.try_lock_shared()? {
        return Ok(false);
    }

    // Second file: on any failure the already held shared lock on `a` must be released.
    let got_b = match b.try_lock_shared() {
        Ok(got) => got,
        Err(err) => {
            let _ = a.unlock();
            return Err(err);
        }
    };

    if !got_b {
        a.unlock()?;
        return Ok(false);
    }

    // Both acquired: unlock both before reporting success.
    let first = b.unlock();
    let second = a.unlock();
    first.and(second)?;
    Ok(true)
}
