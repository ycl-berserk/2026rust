use std::fs::File;
use std::io;

pub fn is_busy(file: &File) -> io::Result<bool> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(false)
    } else {
        Ok(true)
    }
}
