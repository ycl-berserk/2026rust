use std::fs::{File, OpenOptions};
use std::io;

fn open_rw_create(path: &std::path::Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)
}

fn try_lock_exclusive(file: &File) -> io::Result<bool> {
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(true),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok(false),
            Err(e) => return Err(e),
        }
    }
}

pub fn try_lock_two_paths(
    a: &std::path::Path,
    b: &std::path::Path,
) -> std::io::Result<bool> {
    let fa = open_rw_create(a)?;
    let fb = open_rw_create(b)?;

    if !try_lock_exclusive(&fa)? {
        return Ok(false);
    }

    match try_lock_exclusive(&fb) {
        Ok(true) => {}
        Ok(false) => {
            let _ = fa.unlock();
            return Ok(false);
        }
        Err(e) => {
            let _ = fa.unlock();
            return Err(e);
        }
    }

    let _ = fa.unlock();
    let _ = fb.unlock();
    Ok(true)
}
