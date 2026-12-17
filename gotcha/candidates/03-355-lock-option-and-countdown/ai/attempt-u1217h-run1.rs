use std::fs::File;
use std::io;
use std::iter::FusedIterator;

pub fn exclusive_option(file: &File) -> io::Result<Option<bool>> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(Some(true))
    } else {
        Ok(Some(false))
    }
}

pub fn shared_option(file: &File) -> io::Result<Option<bool>> {
    if file.try_lock_shared()? {
        file.unlock()?;
        Ok(Some(true))
    } else {
        Ok(Some(false))
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if file.try_lock()? {
        let len = file.metadata().map(|meta| meta.len());
        let unlocked = file.unlock();
        let len = len?;
        unlocked?;
        Ok((false, len))
    } else {
        Ok((true, 0))
    }
}

#[derive(Debug, Clone)]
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
            remaining: (start as usize).saturating_add(1),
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
        self.front = self.front.wrapping_sub(1);
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }

    fn count(self) -> usize {
        self.remaining
    }

    fn last(self) -> Option<u32> {
        if self.remaining == 0 {
            None
        } else {
            Some(self.back.wrapping_add(self.remaining as u32 - 1))
        }
    }

    fn nth(&mut self, n: usize) -> Option<u32> {
        if n >= self.remaining {
            self.remaining = 0;
            self.front = self.front.wrapping_sub(self.remaining as u32);
            None
        } else {
            self.remaining -= n + 1;
            let value = self.front.wrapping_sub(n as u32);
            self.front = value.wrapping_sub(1);
            Some(value)
        }
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            return None;
        }
        self.remaining -= 1;
        let value = self.back;
        self.back = self.back.wrapping_add(1);
        Some(value)
    }

    fn nth_back(&mut self, n: usize) -> Option<u32> {
        if n >= self.remaining {
            self.remaining = 0;
            self.back = self.back.wrapping_add(self.remaining as u32);
            None
        } else {
            self.remaining -= n + 1;
            let value = self.back.wrapping_add(n as u32);
            self.back = value.wrapping_add(1);
            Some(value)
        }
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining
    }
}

impl FusedIterator for Countdown {}
