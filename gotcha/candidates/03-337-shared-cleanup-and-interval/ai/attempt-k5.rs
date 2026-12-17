use std::fs::File;
use std::io;

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if !a.try_lock_shared()? {
        return Ok(false);
    }

    match b.try_lock_shared() {
        Ok(true) => {}
        Ok(false) => {
            let _ = a.unlock();
            return Ok(false);
        }
        Err(err) => {
            let _ = a.unlock();
            return Err(err);
        }
    }

    let _ = a.unlock();
    let _ = b.unlock();
    Ok(true)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Interval {
    pub start: i32,
    pub end: i32,
}

impl std::convert::TryFrom<(i32, i32)> for Interval {
    type Error = &'static str;

    fn try_from((start, end): (i32, i32)) -> Result<Self, Self::Error> {
        if start > end {
            return Err("start must not be greater than end");
        }
        Ok(Interval { start, end })
    }
}

impl std::convert::TryFrom<[i32; 2]> for Interval {
    type Error = &'static str;

    fn try_from(value: [i32; 2]) -> Result<Self, Self::Error> {
        let [start, end] = value;
        if start > end {
            return Err("start must not be greater than end");
        }
        Ok(Interval { start, end })
    }
}
