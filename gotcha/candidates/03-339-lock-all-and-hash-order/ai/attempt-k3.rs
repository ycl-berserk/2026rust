use std::fs::TryLockError;
use std::hash::{Hash, Hasher};

fn unlock_all(files: &[&std::fs::File]) {
    for file in files {
        let _ = file.unlock();
    }
}

pub fn lock_all(files: &[&std::fs::File]) -> std::io::Result<bool> {
    let mut acquired: Vec<&std::fs::File> = Vec::with_capacity(files.len());
    for &file in files {
        match file.try_lock() {
            Ok(()) => acquired.push(file),
            Err(TryLockError::WouldBlock) => {
                unlock_all(&acquired);
                return Ok(false);
            }
            Err(TryLockError::Error(e)) => {
                unlock_all(&acquired);
                return Err(e);
            }
            Err(e) => {
                unlock_all(&acquired);
                return Err(std::io::Error::other(e.to_string()));
            }
        }
    }
    unlock_all(&acquired);
    Ok(true)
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
