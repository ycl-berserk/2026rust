use std::fs::File;
use std::io;
use std::iter::FusedIterator;

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    if file.try_lock_shared()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if file.try_lock()? {
        let len = file.metadata()?.len();
        file.unlock()?;
        Ok((false, len))
    } else {
        Ok((true, 0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Countdown {
    start: u32,
    front: u64,
    len: u64,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            start,
            front: 0,
            len: u64::from(start) + 1,
        }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.len == 0 {
            return None;
        }
        let value = (u64::from(self.start) - self.front) as u32;
        self.front += 1;
        self.len -= 1;
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.len as usize;
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        let value = (u64::from(self.start) - self.front - self.len) as u32;
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.len as usize
    }
}

impl FusedIterator for Countdown {}
