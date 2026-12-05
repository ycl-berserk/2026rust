use std::fs::TryLockError;

fn probe(
    file: &std::fs::File,
    result: Result<(), TryLockError>,
) -> std::io::Result<Option<bool>> {
    match result {
        Ok(()) => {
            file.unlock()?;
            Ok(Some(true))
        }
        Err(TryLockError::WouldBlock) => Ok(Some(false)),
        Err(TryLockError::Error(e)) => Err(e),
        #[allow(unreachable_patterns)]
        Err(e) => Err(std::io::Error::other(format!("{e:?}"))),
    }
}

pub fn exclusive_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    probe(file, file.try_lock())
}

pub fn shared_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    probe(file, file.try_lock_shared())
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok((false, file.metadata()?.len()))
        }
        Err(TryLockError::WouldBlock) => Ok((true, 0)),
        Err(TryLockError::Error(e)) => Err(e),
        #[allow(unreachable_patterns)]
        Err(e) => Err(std::io::Error::other(format!("{e:?}"))),
    }
}
