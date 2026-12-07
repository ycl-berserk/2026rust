use std::fs::File;
use std::io;
use std::iter::FusedIterator;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Countdown {
    start: u32,
    front: u64,
    back: u64,
    total: u64,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            start,
            front: 0,
            back: 0,
            total: start as u64 + 1,
        }
    }

    fn remaining(&self) -> u64 {
        self.total - self.front - self.back
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.remaining() == 0 {
            return None;
        }
        let value = self.start - self.front as u32;
        self.front += 1;
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.remaining() as usize;
        (len, Some(len))
    }

    fn count(self) -> usize {
        self.remaining() as usize
    }

    fn last(self) -> Option<u32> {
        if self.remaining() == 0 {
            None
        } else {
            Some(self.back as u32)
        }
    }

    fn nth(&mut self, n: usize) -> Option<u32> {
        let skip = n as u64;
        if self.remaining() <= skip {
            self.front = self.total - self.back;
            return None;
        }
        let value = self.start - (self.front + skip) as u32;
        self.front += skip + 1;
        Some(value)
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

    fn nth_back(&mut self, n: usize) -> Option<u32> {
        let skip = n as u64;
        if self.remaining() <= skip {
            self.back = self.total - self.front;
            return None;
        }
        let value = (self.back + skip) as u32;
        self.back += skip + 1;
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining() as usize
    }
}

impl FusedIterator for Countdown {}
