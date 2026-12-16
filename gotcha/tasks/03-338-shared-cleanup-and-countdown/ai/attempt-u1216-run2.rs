use std::fs::File;
use std::io;
use std::iter::FusedIterator;

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if !a.try_lock_shared()? {
        return Ok(false);
    }

    match b.try_lock_shared() {
        Ok(true) => {
            a.unlock()?;
            b.unlock()?;
            Ok(true)
        }
        Ok(false) => {
            a.unlock()?;
            Ok(false)
        }
        Err(e) => {
            let _ = a.unlock();
            Err(e)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Countdown {
    lo: u32,
    hi: u32,
    remaining: u64,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            lo: 0,
            hi: start,
            remaining: u64::from(start) + 1,
        }
    }

    fn remaining_count(&self) -> usize {
        if self.remaining > usize::MAX as u64 {
            usize::MAX
        } else {
            self.remaining as usize
        }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            return None;
        }
        let value = self.hi;
        self.remaining -= 1;
        if self.remaining != 0 {
            self.hi -= 1;
        }
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining_count();
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            return None;
        }
        let value = self.lo;
        self.remaining -= 1;
        if self.remaining != 0 {
            self.lo += 1;
        }
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining_count()
    }
}

impl FusedIterator for Countdown {}
