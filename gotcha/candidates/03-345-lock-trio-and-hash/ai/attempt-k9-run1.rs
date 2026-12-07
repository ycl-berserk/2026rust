use std::fs::File;
use std::hash::Hasher;
use std::io;

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    if file.try_lock_shared()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if file.try_lock()? {
        let len = file.metadata()?.len();
        file.unlock()?;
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

impl std::hash::Hash for Pair {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.second);
        state.write_i32(self.first);
    }
}
