use std::fs::File;
use std::io;

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if !a.try_lock_shared()? {
        return Ok(false);
    }
    if !b.try_lock_shared()? {
        let ra = a.unlock();
        ra?;
        return Ok(false);
    }
    let ra = a.unlock();
    let rb = b.unlock();
    ra?;
    rb?;
    Ok(true)
}

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    if !file.try_lock_exclusive()? {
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
    if !file.try_lock_exclusive()? {
        return Ok((true, 0));
    }
    file.unlock()?;
    let len = file.metadata()?.len();
    Ok((false, len))
}
