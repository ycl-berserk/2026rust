use std::fs::TryLockError;
use std::io;

fn blocked(e: TryLockError) -> std::io::Result<()> {
    if matches!(e, TryLockError::WouldBlock) {
        Ok(())
    } else if let TryLockError::Error(err) = e {
        Err(err)
    } else {
        Err(std::io::Error::other("unrecognized lock error"))
    }
}

pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(e) => {
            blocked(e)?;
            Ok(false)
        }
    }
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(e) => {
            blocked(e)?;
            Ok(false)
        }
    }
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok((false, file.metadata()?.len()))
        }
        Err(e) => {
            blocked(e)?;
            Ok((true, 0))
        }
    }
}

pub fn make_pipe() -> std::io::Result<(std::io::PipeReader, std::io::PipeWriter)> {
    std::io::pipe()
}
