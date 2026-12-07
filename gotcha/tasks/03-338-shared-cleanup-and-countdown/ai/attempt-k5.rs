use std::fs::{File, TryLockError};
use std::io;
use std::iter::FusedIterator;

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if !try_shared(a)? {
        return Ok(false);
    }
    if !try_shared(b)? {
        let _ = a.unlock();
        return Ok(false);
    }
    let _ = a.unlock();
    let _ = b.unlock();
    Ok(true)
}

fn try_shared(f: &File) -> io::Result<bool> {
    match f.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Countdown {
    start: u64,
    front: u64,
    back: u64,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            start: u64::from(start),
            front: 0,
            back: 0,
        }
    }

    fn remaining(&self) -> u64 {
        (self.start + 1)
            .saturating_sub(self.front)
            .saturating_sub(self.back)
    }

    fn remaining_usize(&self) -> usize {
        usize::try_from(self.remaining()).unwrap_or(usize::MAX)
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.remaining() == 0 {
            return None;
        }
        let value = (self.start - self.front) as u32;
        self.front += 1;
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining_usize();
        (n, Some(n))
    }

    fn count(self) -> usize {
        self.remaining_usize()
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.remaining() == 0 {
            return None;
        }
        let value = self.back as u32;
        self.back += 1;
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {}

impl FusedIterator for Countdown {}
