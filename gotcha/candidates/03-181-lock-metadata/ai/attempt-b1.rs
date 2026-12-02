use std::fs::TryLockError;
use std::io;

pub fn try_lock_metadata(file: &std::fs::File) -> io::Result<Option<(u64, bool)>> {
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(None),
        Err(TryLockError::Error(e)) => return Err(e),
    }

    let result = file.metadata().map(|md| {
        let len = md.len();
        (len, len == 0)
    });

    let _ = file.unlock();

    match result {
        Ok(value) => Ok(Some(value)),
        Err(e) => Err(e),
    }
}
