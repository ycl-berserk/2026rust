pub fn try_lock_str(file: &std::fs::File) -> std::io::Result<&'static str> {
    match file.try_lock() {
        Ok(()) => {
            let _ = file.unlock();
            Ok("free")
        }
        Err(std::fs::TryLockError::Error(err)) => Err(err),
        Err(_) => Ok("busy"),
    }
}
