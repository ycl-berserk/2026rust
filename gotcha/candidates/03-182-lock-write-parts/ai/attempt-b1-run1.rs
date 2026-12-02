use std::fs::File;
use std::fs::TryLockError;
use std::io::{self, Seek, SeekFrom, Write};

fn write_parts(file: &mut File, parts: &[&[u8]]) -> io::Result<()> {
    file.set_len(0)?;
    file.seek(SeekFrom::Start(0))?;
    for part in parts {
        file.write_all(part)?;
    }
    file.flush()
}

pub fn try_write_parts(file: &mut File, parts: &[&[u8]]) -> std::io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(TryLockError::Error(e)) => return Err(e),
    }

    let write_result = write_parts(file, parts);
    let unlock_result = file.unlock();

    write_result.and(unlock_result)?;
    Ok(true)
}
