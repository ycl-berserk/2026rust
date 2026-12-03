use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::Path;

fn open_for_lock(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)
}

fn try_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Err(e) if e.kind() == ErrorKind::WouldBlock => Ok(false),
        other => other,
    }
}

fn unlock_best_effort(file: &File) -> Option<io::Error> {
    file.unlock().err()
}

pub fn try_lock_two_paths(a: &Path, b: &Path) -> io::Result<bool> {
    let fa = open_for_lock(a)?;
    let fb = open_for_lock(b)?;

    if !try_exclusive(&fa)? {
        return Ok(false);
    }

    let got_b = match try_exclusive(&fb) {
        Ok(got) => got,
        Err(e) => {
            let _ = fa.unlock();
            return Err(e);
        }
    };

    if !got_b {
        let _ = fa.unlock();
        return Ok(false);
    }

    let err_a = unlock_best_effort(&fa);
    let err_b = unlock_best_effort(&fb);
    match err_a.or(err_b) {
        Some(e) => Err(e),
        None => Ok(true),
    }
}
