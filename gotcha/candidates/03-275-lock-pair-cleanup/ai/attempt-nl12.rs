use std::fs::{File, TryLockError};
use std::io;

pub fn lock_both(a: &File, b: &File) -> io::Result<bool> {
    if let Err(e) = a.try_lock() {
        return match e {
            TryLockError::WouldBlock => Ok(false),
            TryLockError::Error(e) => Err(e),
        };
    }

    match b.try_lock() {
        Ok(()) => {
            let res_b = b.unlock();
            let res_a = a.unlock();
            match (res_a, res_b) {
                (Ok(()), Ok(())) => Ok(true),
                (Err(e), _) => Err(e),
                (_, Err(e)) => Err(e),
            }
        }
        Err(TryLockError::WouldBlock) => a.unlock().map(|()| false),
        Err(TryLockError::Error(e)) => {
            let _ = a.unlock();
            Err(e)
        }
    }
}
