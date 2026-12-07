use std::fs::TryLockError;

pub fn busy_and_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock();
            let len = file.metadata()?.len();
            Ok((false, len))
        }
        Err(e) if matches!(e, TryLockError::WouldBlock) => Ok((true, 0)),
        Err(e) => Err(e.into()),
    }
}
