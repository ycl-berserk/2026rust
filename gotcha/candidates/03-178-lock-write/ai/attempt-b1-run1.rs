use std::fs::TryLockError;
use std::io::{self, Seek, SeekFrom, Write};

fn overwrite(file: &mut std::fs::File, data: &[u8]) -> io::Result<()> {
    file.set_len(0)?;
    file.seek(SeekFrom::Start(0))?;
    file.write_all(data)?;
    file.flush()
}

pub fn try_write(file: &mut std::fs::File, data: &[u8]) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(TryLockError::Error(e)) => return Err(e),
        #[allow(unreachable_patterns)]
        Err(e) => return Err(io::Error::other(format!("{e:?}"))),
    }

    let written = overwrite(file, data);
    let unlocked = file.unlock();

    match (written, unlocked) {
        (Ok(()), Ok(())) => Ok(true),
        (Err(e), _) => Err(e),
        (Ok(()), Err(e)) => Err(e),
    }
}
