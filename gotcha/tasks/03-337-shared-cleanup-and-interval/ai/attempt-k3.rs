use std::convert::TryFrom;
use std::fs::File;
use std::io;

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if !a.try_lock_shared()? {
        return Ok(false);
    }

    if !b.try_lock_shared()? {
        let _ = a.unlock();
        return Ok(false);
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

impl Interval {
    fn build(start: i32, end: i32) -> Result<Self, &'static str> {
        if start > end {
            Err("invalid interval: start is greater than end")
        } else {
            Ok(Interval { start, end })
        }
    }
}

impl TryFrom<(i32, i32)> for Interval {
    type Error = &'static str;

    fn try_from(value: (i32, i32)) -> Result<Self, Self::Error> {
        Interval::build(value.0, value.1)
    }
}

impl TryFrom<[i32; 2]> for Interval {
    type Error = &'static str;

    fn try_from(value: [i32; 2]) -> Result<Self, Self::Error> {
        Interval::build(value[0], value[1])
    }
}
