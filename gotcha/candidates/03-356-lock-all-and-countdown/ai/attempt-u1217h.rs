use std::fs::{File, TryLockError};
use std::io;
use std::iter::{DoubleEndedIterator, ExactSizeIterator, FusedIterator, Iterator};

fn unlock_all(files: &[&File]) {
    for f in files {
        let _ = f.unlock();
    }
}

pub fn lock_all(files: &[&File]) -> io::Result<bool> {
    let mut locked: Vec<&File> = Vec::with_capacity(files.len());
    for &file in files {
        match file.try_lock() {
            Ok(()) => locked.push(file),
            Err(err) => {
                unlock_all(&locked);
                return match err {
                    TryLockError::WouldBlock => Ok(false),
                    TryLockError::Error(e) => Err(e),
                    _ => Ok(false),
                };
            }
        }
    }
    unlock_all(&locked);
    Ok(true)
}

#[derive(Debug, Clone, Copy)]
pub struct Countdown {
    front: u32,
    back: u32,
    remaining: u64,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            front: start,
            back: 0,
            remaining: u64::from(start) + 1,
        }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            return None;
        }
        let value = self.front;
        self.remaining -= 1;
        if self.remaining > 0 {
            self.front -= 1;
        }
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining as usize;
        (n, Some(n))
    }

    fn count(self) -> usize {
        self.remaining as usize
    }

    fn last(self) -> Option<u32> {
        if self.remaining == 0 {
            None
        } else {
            Some(self.back)
        }
    }

    fn nth(&mut self, n: usize) -> Option<u32> {
        let n = n as u64;
        if n >= self.remaining {
            self.remaining = 0;
            return None;
        }
        let value = self.front - (n as u32);
        self.remaining -= n + 1;
        if self.remaining > 0 {
            self.front = value - 1;
        }
        Some(value)
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            return None;
        }
        let value = self.back;
        self.remaining -= 1;
        if self.remaining > 0 {
            self.back += 1;
        }
        Some(value)
    }

    fn nth_back(&mut self, n: usize) -> Option<u32> {
        let n = n as u64;
        if n >= self.remaining {
            self.remaining = 0;
            return None;
        }
        let value = self.back + (n as u32);
        self.remaining -= n + 1;
        if self.remaining > 0 {
            self.back = value + 1;
        }
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining as usize
    }
}

impl FusedIterator for Countdown {}
