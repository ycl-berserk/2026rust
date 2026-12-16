use std::fs::{File, TryLockError};
use std::io;
use std::iter::FusedIterator;

fn try_shared_one(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if !try_shared_one(a)? {
        return Ok(false);
    }

    match try_shared_one(b) {
        Ok(true) => {}
        Ok(false) => {
            a.unlock()?;
            return Ok(false);
        }
        Err(e) => {
            let _ = a.unlock();
            return Err(e);
        }
    }

    let unlock_a = a.unlock();
    let unlock_b = b.unlock();
    unlock_a?;
    unlock_b?;
    Ok(true)
}

pub struct Countdown {
    front: u64,
    back: u64,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            front: 0,
            back: start as u64 + 1,
        }
    }

    fn remaining(&self) -> u64 {
        self.back.saturating_sub(self.front)
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.front < self.back {
            let value = self.front;
            self.front += 1;
            Some(value as u32)
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining() as usize;
        (n, Some(n))
    }

    fn nth(&mut self, n: usize) -> Option<u32> {
        let n = n as u64;
        if n < self.remaining() {
            self.front += n;
            self.next()
        } else {
            self.front = self.back;
            None
        }
    }

    fn last(self) -> Option<u32> {
        if self.front < self.back {
            Some((self.back - 1) as u32)
        } else {
            None
        }
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.front < self.back {
            self.back -= 1;
            Some(self.back as u32)
        } else {
            None
        }
    }

    fn nth_back(&mut self, n: usize) -> Option<u32> {
        let n = n as u64;
        if n < self.remaining() {
            self.back -= n;
            self.next_back()
        } else {
            self.back = self.front;
            None
        }
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining() as usize
    }
}

impl FusedIterator for Countdown {}
