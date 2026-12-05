#![forbid(unsafe_code)]

use std::fs::File;
use std::io::{self, ErrorKind};

fn unlock_all(files: &[&File]) -> io::Result<()> {
    let mut first_error = None;

    for file in files {
        if let Err(error) = file.unlock() {
            if first_error.is_none() {
                first_error = Some(error);
            }
        }
    }

    match first_error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

pub fn lock_all(files: &[&File]) -> io::Result<bool> {
    let mut locked = 0usize;
    let mut result = Ok(true);

    for file in files {
        match file.try_lock() {
            Ok(true) => locked += 1,
            Ok(false) => {
                result = Ok(false);
                break;
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                result = Ok(false);
                break;
            }
            Err(error) => {
                result = Err(error);
                break;
            }
        }
    }

    let released = unlock_all(&files[..locked]);

    match result {
        Ok(true) => {
            released?;
            Ok(true)
        }
        Ok(false) => Ok(false),
        Err(error) => Err(error),
    }
}
