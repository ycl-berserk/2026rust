use std::fs::File;
use std::io;

pub fn exclusive_flag(file: &std::fs::File) -> std::io::Result<bool> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn shared_flag(file: &std::fs::File) -> std::io::Result<bool> {
    if file.try_lock_shared()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn busy_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(Some(false))
    } else {
        Ok(Some(true))
    }
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    if file.try_lock()? {
        file.unlock()?;
        let len = std::fs::File::metadata(file)?.len();
        Ok((false, len))
    } else {
        Ok((true, 0))
    }
}
