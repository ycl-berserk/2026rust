use std::fs::File;
use std::fs::TryLockError;
use std::io;
use std::path::Path;

pub fn try_shared_path(path: &Path) -> io::Result<bool> {
    let file = File::open(path)?;

    match file.try_lock_shared() {
        Ok(()) => {
            let _ = file.unlock();
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(other) => Err(other.into()),
    }
}
