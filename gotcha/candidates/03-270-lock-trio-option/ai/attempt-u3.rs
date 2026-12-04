use std::fs::File;
use std::io;

pub fn exclusive_flag(file: &File) -> io::Result<bool> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn shared_flag(file: &File) -> io::Result<bool> {
    if file.try_lock_shared()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn busy_option(file: &File) -> io::Result<Option<bool>> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(Some(false))
    } else {
        Ok(Some(true))
    }
}
