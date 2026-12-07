use std::fs::{File, TryLockError};
use std::hash::{Hash, Hasher};
use std::io;

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if let Err(e) = a.try_lock_shared() {
        return match e {
            TryLockError::WouldBlock => Ok(false),
            TryLockError::Error(err) => Err(err),
        };
    }

    if let Err(e) = b.try_lock_shared() {
        let _ = a.unlock();
        return match e {
            TryLockError::WouldBlock => Ok(false),
            TryLockError::Error(err) => Err(err),
        };
    }

    let _ = b.unlock();
    let _ = a.unlock();
    Ok(true)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pair {
    pub first: i32,
    pub second: i32,
}

impl Hash for Pair {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.second);
        state.write_i32(self.first);
    }
}
