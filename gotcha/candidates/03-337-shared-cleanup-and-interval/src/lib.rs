use std::fs::{File, TryLockError};
use std::io;

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    match a.try_lock_shared() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(TryLockError::Error(error)) => return Err(error),
    }

    match b.try_lock_shared() {
        Ok(()) => {
            a.unlock()?;
            b.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => {
            a.unlock()?;
            Ok(false)
        }
        Err(TryLockError::Error(error)) => {
            let _ = a.unlock();
            Err(error)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interval {
    pub start: i32,
    pub end: i32,
}

impl TryFrom<(i32, i32)> for Interval {
    type Error = &'static str;

    fn try_from(value: (i32, i32)) -> Result<Self, Self::Error> {
        if value.0 <= value.1 {
            Ok(Interval {
                start: value.0,
                end: value.1,
            })
        } else {
            Err("start must not exceed end")
        }
    }
}

impl TryFrom<[i32; 2]> for Interval {
    type Error = &'static str;

    fn try_from(value: [i32; 2]) -> Result<Self, Self::Error> {
        Interval::try_from((value[0], value[1]))
    }
}
