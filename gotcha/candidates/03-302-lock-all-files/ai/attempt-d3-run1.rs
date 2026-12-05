#![forbid(unsafe_code)]

use std::fs::File;
use std::io;

fn release(files: &[&File], count: usize) {
    for file in files.iter().take(count) {
        let _ = file.unlock();
    }
}

pub fn lock_all(files: &[&File]) -> io::Result<bool> {
    let mut locked = 0usize;

    while locked < files.len() {
        match files[locked].try_lock() {
            Ok(true) => locked += 1,
            Ok(false) => {
                release(files, locked);
                return Ok(false);
            }
            Err(err) => {
                release(files, locked);
                return Err(err);
            }
        }
    }

    release(files, locked);
    Ok(true)
}
