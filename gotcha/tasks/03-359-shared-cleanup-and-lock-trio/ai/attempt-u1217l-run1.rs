use std::fs::File;
use std::io;

fn try_shared(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(v) => Ok(v),
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
        Err(e) => Err(e),
    }
}

fn try_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(v) => Ok(v),
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if !try_shared(a)? {
        return Ok(false);
    }
    if !try_shared(b)? {
        a.unlock()?;
        return Ok(false);
    }
    let first = a.unlock();
    let second = b.unlock();
    first?;
    second?;
    Ok(true)
}

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    if !try_exclusive(file)? {
        return Ok(false);
    }
    file.unlock()?;
    Ok(true)
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    if !try_shared(file)? {
        return Ok(false);
    }
    file.unlock()?;
    Ok(true)
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if !try_exclusive(file)? {
        return Ok((true, 0));
    }
    let len = file.metadata()?.len();
    file.unlock()?;
    Ok((false, len))
}
