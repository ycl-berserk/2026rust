use std::fs::File;
use std::io;

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if !a.try_lock_shared()? {
        return Ok(false);
    }
    if !b.try_lock_shared()? {
        a.unlock()?;
        return Ok(false);
    }
    let ub = b.unlock();
    let ua = a.unlock();
    ub?;
    ua?;
    Ok(true)
}

pub fn make_pipe() -> io::Result<(io::PipeReader, io::PipeWriter)> {
    io::pipe()
}
