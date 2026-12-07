#![forbid(unsafe_code)]

use std::fs::File;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    if file.try_lock_shared()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    let busy = !exclusive_ok(file)?;
    Ok((busy, file.metadata()?.len()))
}

pub fn try_update(
    atom: &AtomicUsize,
    mut f: impl FnMut(usize) -> Option<usize>,
) -> Result<usize, usize> {
    let mut current = atom.load(Ordering::SeqCst);
    loop {
        match f(current) {
            Some(next) => {
                match atom.compare_exchange(current, next, Ordering::SeqCst, Ordering::SeqCst) {
                    Ok(prev) => return Ok(prev),
                    Err(actual) => current = actual,
                }
            }
            None => return Err(current),
        }
    }
}
