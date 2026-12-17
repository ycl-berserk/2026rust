use std::fs::{File, TryLockError};
use std::io;
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // Poisoned locks still hand back the guard inside PoisonError.
    let mut guard = match lock.write() {
        Ok(guard) => guard,
        Err(poison) => PoisonError::into_inner(poison),
    };

    update(&mut *guard);

    // Atomic downgrade: no window in which another writer can get in.
    RwLockWriteGuard::downgrade(guard)
}

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    // Try `a` first: a busy file is not an error.
    match a.try_lock_shared() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(_) => {
            // Poisoned: the lock may be held anyway, release before bailing out.
            let _ = a.unlock();
            return Err(io::Error::other("shared file lock is poisoned"));
        }
    }

    // Then `b`: whatever happens, `a` must not stay locked on failure paths.
    match b.try_lock_shared() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            a.unlock()?;
            return Ok(false);
        }
        Err(_) => {
            let _ = b.unlock();
            a.unlock()?;
            return Err(io::Error::other("shared file lock is poisoned"));
        }
    }

    // Both shared locks were taken: release both before reporting success.
    let release_a = a.unlock();
    let release_b = b.unlock();
    release_a?;
    release_b?;
    Ok(true)
}
