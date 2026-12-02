use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

pub fn increment_counter(path: &Path) -> io::Result<Option<u64>> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)?;

    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(None),
        Err(TryLockError::Error(e)) => return Err(e),
    }

    let result = bump(&mut file);

    let _ = file.unlock();

    result
}

fn bump(file: &mut File) -> io::Result<Option<u64>> {
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let current = match contents.trim() {
        "" => 0,
        s => s
            .parse::<u64>()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "counter is not a valid u64"))?,
    };

    let new_value = current
        .checked_add(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "counter overflow"))?;

    let text = new_value.to_string();

    file.seek(SeekFrom::Start(0))?;
    file.write_all(text.as_bytes())?;
    file.set_len(text.len() as u64)?;
    file.flush()?;

    Ok(Some(new_value))
}
