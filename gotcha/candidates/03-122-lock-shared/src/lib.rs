//! 1.89 的共享锁 / 排他锁；`try_lock*` 失败用 `TryLockError`。

use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_shared(file: &File) -> Result<bool, io::Error> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn lock_shared(file: &File) -> Result<(), io::Error> {
    file.lock_shared()
}

pub fn unlock(file: &File) -> Result<(), io::Error> {
    file.unlock()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::OpenOptions;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    #[test]
    fn shared_then_exclusive() {
        let mut path = std::env::temp_dir();
        path.push(format!(
            "rbench-lock-shared-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::write(&path, b"x").unwrap();
        let first = OpenOptions::new().read(true).write(true).open(&path).unwrap();
        let second = OpenOptions::new().read(true).write(true).open(&path).unwrap();

        assert_eq!(try_lock_shared(&first).unwrap(), true);
        assert_eq!(try_lock_shared(&second).unwrap(), true);
        assert_eq!(try_lock_exclusive(&first).unwrap(), false);

        unlock(&first).unwrap();
        unlock(&second).unwrap();
        assert_eq!(try_lock_exclusive(&first).unwrap(), true);
        unlock(&first).unwrap();

        drop(first);
        drop(second);
        let _ = std::fs::remove_file(path);
    }
}
