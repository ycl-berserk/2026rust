use std::fs::{File, TryLockError};
use std::io;
use std::time::Instant;

// (busy, elapsed_nanos): busy flag + probe cost in nanoseconds
#[allow(unreachable_patterns)]
pub fn is_busy_tuple(file: &File) -> io::Result<(bool, u64)> {
    let started = Instant::now();

    let busy = match file.try_lock() {
        Ok(()) => false,
        Err(TryLockError::WouldBlock) => true,
        Err(TryLockError::Error(e)) => return Err(e),
        Err(e) => return Err(io::Error::other(format!("{e:?}"))),
    };

    if !busy {
        file.unlock()?;
    }

    let elapsed = started.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64;
    Ok((busy, elapsed))
}
