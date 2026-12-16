use std::fs::{File, TryLockError};
use std::io;
use std::iter::FusedIterator;

fn lock_outcome(result: Result<(), TryLockError>) -> io::Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(e) => Err(match e {
            TryLockError::Io(err) => err,
            other => io::Error::new(io::ErrorKind::Other, format!("{other}")),
        }),
    }
}

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    let acquired = lock_outcome(file.try_lock())?;
    if acquired {
        file.unlock()?;
    }
    Ok(acquired)
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    let acquired = lock_outcome(file.try_lock_shared())?;
    if acquired {
        file.unlock()?;
    }
    Ok(acquired)
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    let acquired = lock_outcome(file.try_lock())?;
    if acquired {
        file.unlock()?;
        Ok((false, file.metadata()?.len()))
    } else {
        Ok((true, 0))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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

    fn remaining_usize(&self) -> usize {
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
        self.remaining -= 1;
        let value = self.front;
        if self.remaining > 0 {
            self.front -= 1;
        }
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining_usize();
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            return None;
        }
        self.remaining -= 1;
        let value = self.back;
        if self.remaining > 0 {
            self.back += 1;
        }
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining_usize()
    }
}

impl FusedIterator for Countdown {}
