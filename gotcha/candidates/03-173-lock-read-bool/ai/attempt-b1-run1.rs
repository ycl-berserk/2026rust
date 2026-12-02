use std::fs::TryLockError;
use std::io::{self, Read};

pub fn try_read_all(file: &mut std::fs::File) -> std::io::Result<Option<String>> {
    if let Err(e) = file.try_lock_shared() {
        return match e {
            TryLockError::WouldBlock => Ok(None),
            err => Err(io::Error::new(io::ErrorKind::Other, format!("{err:?}"))),
        };
    }

    let mut text = String::new();
    let result = file.read_to_string(&mut text).map(|_| text);

    let _ = file.unlock();

    result.map(Some)
}
