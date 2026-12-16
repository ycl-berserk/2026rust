use std::fs::{File, TryLockError};
use std::io;

fn try_shared(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(err)) => Err(err),
        #[allow(unreachable_patterns)]
        Err(_) => Err(io::Error::other("unknown file lock error")),
    }
}

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    // 先锁 a：忙则完全不碰 b
    if !try_shared(a)? {
        return Ok(false);
    }

    // a 已持有共享锁，再锁 b：b 忙则必须先释放 a
    if !try_shared(b)? {
        let _ = a.unlock();
        return Ok(false);
    }

    // 两个共享锁都拿到了，依次解锁后返回成功
    let ra = a.unlock();
    let rb = b.unlock();
    ra?;
    rb?;
    Ok(true)
}

#[derive(Debug, PartialEq, Eq)]
pub struct Interval {
    pub start: i32,
    pub end: i32,
}

impl TryFrom<(i32, i32)> for Interval {
    type Error = &'static str;

    fn try_from(value: (i32, i32)) -> Result<Self, Self::Error> {
        let (start, end) = value;
        if start > end {
            Err("start must be <= end")
        } else {
            Ok(Interval { start, end })
        }
    }
}

impl TryFrom<[i32; 2]> for Interval {
    type Error = &'static str;

    fn try_from(value: [i32; 2]) -> Result<Self, Self::Error> {
        Interval::try_from((value[0], value[1]))
    }
}
