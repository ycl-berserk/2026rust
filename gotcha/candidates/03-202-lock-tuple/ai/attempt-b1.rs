use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_tuple(file: &File) -> io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            let len_res = file.metadata().map(|meta| meta.len());
            let unlock_res = file.unlock();
            match (len_res, unlock_res) {
                (Ok(len), Ok(())) => Ok((true, len)),
                (Err(e), _) => Err(e),
                (_, Err(e)) => Err(e),
            }
        }
        Err(TryLockError::WouldBlock) => Ok((false, 0)),
        Err(TryLockError::Error(e)) => Err(e),
    }
}
