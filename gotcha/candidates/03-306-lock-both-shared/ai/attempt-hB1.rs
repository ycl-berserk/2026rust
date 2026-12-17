use std::fs::TryLockError;
use std::io;

fn shared_lock(result: Result<(), TryLockError>) -> io::Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(e) => match e {
            TryLockError::Error(err) => Err(err),
            _ => Err(io::Error::new(
                io::ErrorKind::Other,
                "failed to acquire shared file lock",
            )),
        },
    }
}

pub fn lock_both_shared(a: &std::fs::File, b: &std::fs::File) -> std::io::Result<bool> {
    if !shared_lock(a.try_lock_shared())? {
        return Ok(false);
    }

    match shared_lock(b.try_lock_shared()) {
        Ok(true) => {
            b.unlock();
            a.unlock();
            Ok(true)
        }
        Ok(false) => {
            a.unlock();
            Ok(false)
        }
        Err(err) => {
            a.unlock();
            Err(err)
        }
    }
}
