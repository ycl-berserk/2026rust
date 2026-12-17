use std::fs::{File, TryLockError};
use std::io;
use std::iter::FusedIterator;

pub fn lock_all(files: &[&File]) -> io::Result<bool> {
    let mut acquired: Vec<&File> = Vec::new();
    for file in files {
        match file.try_lock() {
            Ok(()) => acquired.push(file),
            Err(TryLockError::WouldBlock) => {
                for held in acquired {
                    held.unlock()?;
                }
                return Ok(false);
            }
            Err(TryLockError::Error(error)) => {
                for held in acquired {
                    let _ = held.unlock();
                }
                return Err(error);
            }
        }
    }
    for held in acquired {
        held.unlock()?;
    }
    Ok(true)
}

#[derive(Clone, Debug)]
pub struct Countdown {
    front: u32,
    back: u32,
    remaining: usize,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            front: start,
            back: 0,
            remaining: start as usize + 1,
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
        (self.remaining, Some(self.remaining))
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
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining
    }
}

impl FusedIterator for Countdown {}
