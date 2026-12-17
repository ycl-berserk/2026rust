use std::fs::TryLockError;
use std::io;

#[allow(unreachable_patterns)]
fn try_shared(f: &std::fs::File) -> io::Result<bool> {
    match f.try_lock_shared() {
        Ok(Ok(())) => Ok(true),
        Ok(Err(TryLockError::WouldBlock)) => Ok(false),
        Ok(Err(TryLockError::Error(e))) => Err(e),
        Ok(Err(other)) => Err(io::Error::other(format!("{other:?}"))),
        Err(e) => Err(e),
    }
}

pub fn lock_both_shared(a: &std::fs::File, b: &std::fs::File) -> std::io::Result<bool> {
    if !try_shared(a)? {
        return Ok(false);
    }

    let locked_b = match try_shared(b) {
        Ok(v) => v,
        Err(e) => {
            let _ = a.unlock();
            return Err(e);
        }
    };

    if !locked_b {
        a.unlock()?;
        return Ok(false);
    }

    let ra = a.unlock();
    let rb = b.unlock();
    match (ra, rb) {
        (Ok(()), Ok(())) => Ok(true),
        (Err(e), _) | (_, Err(e)) => Err(e),
    }
}
