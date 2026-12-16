use std::fs::File;
use std::io;
use std::iter::FusedIterator;

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    if file.try_lock_shared()? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if file.try_lock()? {
        let len = match file.metadata() {
            Ok(meta) => meta.len(),
            Err(e) => {
                let _ = file.unlock();
                return Err(e);
            }
        };
        file.unlock()?;
        Ok((false, len))
    } else {
        Ok((true, 0))
    }
}

pub struct Countdown {
    front: u32,
    back: u32,
    done: bool,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            front: start,
            back: 0,
            done: false,
        }
    }

    fn remaining(&self) -> usize {
        if self.done {
            0
        } else {
            ((self.front as u64) - (self.back as u64) + 1) as usize
        }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.done {
            return None;
        }
        let value = self.front;
        if self.front == self.back {
            self.done = true;
        } else {
            self.front -= 1;
        }
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining();
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.done {
            return None;
        }
        let value = self.back;
        if self.front == self.back {
            self.done = true;
        } else {
            self.back += 1;
        }
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining()
    }
}

impl FusedIterator for Countdown {}
