use std::fs::{File, TryLockError};
use std::hash::{Hash, Hasher};
use std::io;

pub fn lock_all(files: &[&File]) -> io::Result<bool> {
    let mut acquired: Vec<&File> = Vec::new();
    for file in files {
        match file.try_lock() {
            Ok(()) => acquired.push(file),
            Err(TryLockError::WouldBlock) => {
                for held in acquired {
                    held.unlock()?;
                }
                return Ok(false);
            }
            Err(TryLockError::Error(error)) => {
                for held in acquired {
                    let _ = held.unlock();
                }
                return Err(error);
            }
        }
    }
    for held in acquired {
        held.unlock()?;
    }
    Ok(true)
}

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
