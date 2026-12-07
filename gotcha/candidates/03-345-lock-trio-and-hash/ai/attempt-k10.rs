use std::fs::File;
use std::fs::TryLockError;
use std::hash::Hash;
use std::hash::Hasher;
use std::io;

fn try_lock_outcome(res: Result<(), TryLockError>) -> io::Result<bool> {
    match res {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(err)) => Err(err),
    }
}

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    let locked = try_lock_outcome(file.try_lock())?;
    if locked {
        file.unlock()?;
    }
    Ok(locked)
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    let locked = try_lock_outcome(file.try_lock_shared())?;
    if locked {
        file.unlock()?;
    }
    Ok(locked)
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    let locked = try_lock_outcome(file.try_lock())?;
    if !locked {
        return Ok((true, 0));
    }
    file.unlock()?;
    let len = file.metadata()?.len();
    Ok((false, len))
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
