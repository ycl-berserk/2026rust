use std::fs::{File, FileTimes, OpenOptions, TryLockError};
use std::io::{self, ErrorKind};
use std::path::Path;

pub fn copy_with_lock(source: &Path, destination: &Path) -> io::Result<u64> {
    let mut src = File::open(source)?;
    let meta = src.metadata()?;
    let modified = meta.modified()?;

    let mut dst = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(destination)?;

    match dst.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            return Err(io::Error::new(ErrorKind::WouldBlock, "destination is locked"));
        }
        Err(TryLockError::Error(error)) => return Err(error),
    }

    let result = (|| {
        dst.set_len(0)?;
        let copied = io::copy(&mut src, &mut dst)?;
        dst.set_times(FileTimes::new().set_modified(modified))?;
        Ok(copied)
    })();

    let unlock = dst.unlock();
    match result {
        Ok(copied) => {
            unlock?;
            Ok(copied)
        }
        Err(error) => {
            let _ = unlock;
            Err(error)
        }
    }
}
