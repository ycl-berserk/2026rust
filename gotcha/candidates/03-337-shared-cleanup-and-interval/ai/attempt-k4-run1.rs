use std::convert::TryFrom;
use std::fs::{File, TryLockError};
use std::io;

fn try_lock_shared(f: &File) -> io::Result<bool> {
    match f.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if !try_lock_shared(a)? {
        return Ok(false);
    }

    match try_lock_shared(b) {
        Ok(true) => {
            let _ = a.unlock();
            let _ = b.unlock();
            Ok(true)
        }
        Ok(false) => {
            let _ = a.unlock();
            Ok(false)
        }
        Err(e) => {
            let _ = a.unlock();
            Err(e)
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Interval {
    pub start: i32,
    pub end: i32,
}

impl TryFrom<(i32, i32)> for Interval {
    type Error = &'static str;

    fn try_from(value: (i32, i32)) -> Result<Self, Self::Error> {
        if value.0 > value.1 {
            Err("start must not be greater than end")
        } else {
            Ok(Interval {
                start: value.0,
                end: value.1,
            })
        }
    }
}

impl TryFrom<[i32; 2]> for Interval {
    type Error = &'static str;

    fn try_from(value: [i32; 2]) -> Result<Self, Self::Error> {
        Interval::try_from((value[0], value[1]))
    }
}
