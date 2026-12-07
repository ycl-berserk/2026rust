pub fn busy_and_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata().map(|meta| meta.len());
            let unlocked = file.unlock();
            let len = match len {
                Ok(len) => len,
                Err(err) => return Err(err),
            };
            unlocked?;
            Ok((false, len))
        }
        Err(std::fs::TryLockError::WouldBlock) => Ok((true, 0)),
        Err(std::fs::TryLockError::Error(err)) => Err(err),
        #[allow(unreachable_patterns)]
        Err(_) => Err(std::io::Error::other("unknown file lock error")),
    }
}
