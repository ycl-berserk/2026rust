use std::fs::{File, TryLockError};
use std::io;

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => file.unlock().map(|_| true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => file.unlock().map(|_| true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata().map(|m| m.len());
            let unlocked = file.unlock();
            match len {
                Ok(len) => {
                    unlocked?;
                    Ok((false, len))
                }
                Err(e) => {
                    let _ = unlocked;
                    Err(e)
                }
            }
        }
        Err(TryLockError::WouldBlock) => Ok((true, 0)),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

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
            remaining: start as u64 + 1,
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
        if self.front > 0 {
            self.front -= 1;
        }
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.len();
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            return None;
        }
        let value = self.back;
        self.remaining -= 1;
        if self.back < u32::MAX {
            self.back += 1;
        }
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining as usize
    }
}

impl std::iter::FusedIterator for Countdown {}
