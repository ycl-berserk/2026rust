use std::fs::File;
use std::io;

pub fn busy_and_len(file: &File) -> io::Result<(bool, u64)> {
    let acquired = match file.try_lock() {
        Ok(acquired) => acquired,
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => false,
        Err(e) => return Err(e),
    };

    if !acquired {
        return Ok((true, 0));
    }

    let len = file.metadata().map(|m| m.len());
    let unlocked = file.unlock();

    let len = len?;
    unlocked?;
    Ok((false, len))
}
