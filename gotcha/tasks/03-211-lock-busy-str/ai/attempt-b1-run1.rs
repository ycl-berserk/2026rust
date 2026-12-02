use std::fs::TryLockError;

pub fn is_busy_str(file: &std::fs::File) -> std::io::Result<&'static str> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok("空闲")
        }
        Err(TryLockError::WouldBlock) => Ok("忙"),
        Err(TryLockError::Error(e)) => Err(e),
    }
}
