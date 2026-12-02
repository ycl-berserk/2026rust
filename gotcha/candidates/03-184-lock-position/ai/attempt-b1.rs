use std::fs::{File, TryLockError};
use std::io::{self, Seek};

pub fn try_position(file: &mut File) -> io::Result<Option<u64>> {
    match file.try_lock() {
        Ok(()) => {
            let position = file.stream_position();
            let released = file.unlock();
            match (position, released) {
                (Ok(pos), Ok(())) => Ok(Some(pos)),
                (Err(err), _) | (_, Err(err)) => Err(err),
            }
        }
        Err(e) => {
            if matches!(e, TryLockError::WouldBlock) {
                Ok(None)
            } else if let TryLockError::Error(err) = e {
                Err(err)
            } else {
                Err(io::Error::other("failed to acquire file lock"))
            }
        }
    }
}
