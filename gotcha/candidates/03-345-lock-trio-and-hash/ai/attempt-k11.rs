use std::fs::{File, TryLockError};
use std::hash::{Hash, Hasher};
use std::io;

fn lock_result(result: Result<(), TryLockError>) -> io::Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    let acquired = lock_result(file.try_lock())?;
    if acquired {
        let _ = file.unlock();
    }
    Ok(acquired)
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    let acquired = lock_result(file.try_lock_shared())?;
    if acquired {
        let _ = file.unlock();
    }
    Ok(acquired)
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    if lock_result(file.try_lock())? {
        let _ = file.unlock();
        let len = file.metadata()?.len();
        Ok((false, len))
    } else {
        Ok((true, 0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
