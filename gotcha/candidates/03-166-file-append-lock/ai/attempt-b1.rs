use std::fs::{OpenOptions, TryLockError};
use std::io::Write;

#[allow(unreachable_patterns)]
pub fn append_line(path: &std::path::Path, line: &str) -> std::io::Result<bool> {
    let mut file = OpenOptions::new()
        .read(true)
        .create(true)
        .append(true)
        .open(path)?;

    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(TryLockError::Error(e)) => return Err(e),
        Err(_) => return Err(std::io::Error::other("unknown file lock error")),
    }

    let mut buf = Vec::with_capacity(line.len() + 1);
    buf.extend_from_slice(line.as_bytes());
    buf.push(b'\n');

    let written = match file.write_all(&buf) {
        Ok(()) => file.flush(),
        Err(e) => Err(e),
    };
    let unlocked = file.unlock();

    written?;
    unlocked?;
    Ok(true)
}
