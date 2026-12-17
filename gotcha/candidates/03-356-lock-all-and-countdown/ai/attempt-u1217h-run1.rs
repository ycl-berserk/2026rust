use std::fs::File;
use std::io;
use std::iter::FusedIterator;

fn release_all(locked: &[&File]) {
    for &f in locked {
        let _ = f.unlock();
    }
}

pub fn lock_all(files: &[&std::fs::File]) -> std::io::Result<bool> {
    let mut locked: Vec<&File> = Vec::with_capacity(files.len());
    for &f in files {
        match f.try_lock() {
            Ok(()) => locked.push(f),
            Err(std::fs::TryLockError::WouldBlock) => {
                release_all(&locked);
                return Ok(false);
            }
            Err(e) => {
                release_all(&locked);
                return Err(io::Error::other(e));
            }
        }
    }
    release_all(&locked);
    Ok(true)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

    fn remaining_len(&self) -> usize {
        let n = self.remaining;
        if n > usize::MAX as u64 {
            usize::MAX
        } else {
            n as usize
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
        let n = self.remaining_len();
        (n, Some(n))
    }

    fn count(self) -> usize {
        self.remaining_len()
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
        self.remaining -= n;
        self.front -= n as u32;
        self.next()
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
        self.remaining -= n;
        self.back += n as u32;
        self.next_back()
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining_len()
    }
}

impl FusedIterator for Countdown {}
