use std::fs::{File, TryLockError};
use std::io;
use std::iter::FusedIterator;

fn lock_state(result: Result<(), TryLockError>) -> io::Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(err) => {
            if matches!(err, TryLockError::WouldBlock) {
                Ok(false)
            } else if let TryLockError::Error(e) = err {
                Err(e)
            } else {
                Err(io::Error::other("unknown lock error"))
            }
        }
    }
}

pub fn exclusive_option(file: &File) -> io::Result<Option<bool>> {
    let acquired = lock_state(file.try_lock())?;
    if acquired {
        file.unlock()?;
    }
    Ok(Some(acquired))
}

pub fn shared_option(file: &File) -> io::Result<Option<bool>> {
    let acquired = lock_state(file.try_lock_shared())?;
    if acquired {
        file.unlock()?;
    }
    Ok(Some(acquired))
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if !lock_state(file.try_lock())? {
        return Ok((true, 0));
    }
    let len = file.metadata().map(|m| m.len());
    file.unlock()?;
    Ok((false, len?))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Countdown {
    front: u32,
    back: u32,
    len: u64,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            front: start,
            back: 0,
            len: start as u64 + 1,
        }
    }

    fn remaining(&self) -> usize {
        if self.len > usize::MAX as u64 {
            usize::MAX
        } else {
            self.len as usize
        }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        let value = self.front;
        self.front = self.front.saturating_sub(1);
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining(), Some(self.remaining()))
    }

    fn count(self) -> usize {
        self.remaining()
    }

    fn last(mut self) -> Option<u32> {
        self.next_back()
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        let value = self.back;
        self.back = self.back.saturating_add(1);
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining()
    }
}

impl FusedIterator for Countdown {}
