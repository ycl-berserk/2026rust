use std::fs::File;
use std::io;

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    if !file.try_lock()? {
        return Ok(false);
    }
    file.unlock()?;
    Ok(true)
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    if !file.try_lock_shared()? {
        return Ok(false);
    }
    file.unlock()?;
    Ok(true)
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if !file.try_lock()? {
        return Ok((true, 0));
    }
    let len = match file.metadata() {
        Ok(md) => md.len(),
        Err(err) => {
            let _ = file.unlock();
            return Err(err);
        }
    };
    file.unlock()?;
    Ok((false, len))
}
