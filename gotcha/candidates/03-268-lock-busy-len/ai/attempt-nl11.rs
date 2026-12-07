use std::fs::File;
use std::io::{self, ErrorKind};

pub fn busy_and_len(file: &File) -> io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(true) => {}
        Ok(false) => return Ok((true, 0)),
        Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok((true, 0)),
        Err(e) => return Err(e),
    }

    // 长度在持有锁时取样，随后无论如何都会解锁。
    let len = file.metadata().map(|meta| meta.len());
    let unlocked = file.unlock();

    let len = len?;
    unlocked?;
    Ok((false, len))
}
