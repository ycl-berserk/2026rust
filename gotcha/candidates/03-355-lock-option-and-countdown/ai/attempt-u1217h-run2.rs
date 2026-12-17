use std::fs::{File, TryLockError};
use std::io;
use std::iter::FusedIterator;

fn lock_option(file: &File, result: Result<(), TryLockError>) -> io::Result<Option<bool>> {
    match result {
        Ok(()) => {
            let _ = file.unlock();
            Ok(Some(true))
        }
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Ok(Some(false)),
    }
}

pub fn exclusive_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    lock_option(file, file.try_lock())
}

pub fn shared_option(file: &std::fs::File) -> std::io::Result<Option<bool>> {
    lock_option(file, file.try_lock_shared())
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            let _ = file.unlock();
            Ok((false, file.metadata()?.len()))
        }
        Err(TryLockError::Error(e)) => Err(e),
        Err(_) => Ok((true, 0)),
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
        self.front = self.front.wrapping_sub(1);
        self.remaining -= 1;
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining as usize;
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            return None;
        }
        let value = self.back;
        self.back = self.back.wrapping_add(1);
        self.remaining -= 1;
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining as usize
    }
}

impl FusedIterator for Countdown {}
