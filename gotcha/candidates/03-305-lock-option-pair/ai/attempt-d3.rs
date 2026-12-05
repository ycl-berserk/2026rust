use std::fs::File;
use std::io;

pub fn exclusive_option(file: &File) -> io::Result<Option<bool>> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(Some(true))
    } else {
        Ok(Some(false))
    }
}

pub fn shared_option(file: &File) -> io::Result<Option<bool>> {
    if file.try_lock_shared()? {
        file.unlock()?;
        Ok(Some(true))
    } else {
        Ok(Some(false))
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if file.try_lock()? {
        file.unlock()?;
        Ok((false, file.metadata()?.len()))
    } else {
        Ok((true, 0))
    }
}
