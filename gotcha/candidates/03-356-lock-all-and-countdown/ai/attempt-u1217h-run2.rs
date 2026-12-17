use std::fs::TryLockError;
use std::iter::FusedIterator;

fn unlock_all(files: &[&std::fs::File]) {
    for &f in files.iter().rev() {
        let _ = f.unlock();
    }
}

pub fn lock_all(files: &[&std::fs::File]) -> std::io::Result<bool> {
    let mut locked: Vec<&std::fs::File> = Vec::with_capacity(files.len());
    for &f in files {
        match f.try_lock() {
            Ok(()) => locked.push(f),
            Err(e) => {
                unlock_all(&locked);
                return if matches!(e, TryLockError::WouldBlock) {
                    Ok(false)
                } else {
                    Err(std::io::Error::other(e))
                };
            }
        }
    }
    unlock_all(&locked);
    Ok(true)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Countdown {
    start: u32,
    front: u64,
    back: u64,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            start,
            front: 0,
            back: 0,
        }
    }

    fn remaining(&self) -> u64 {
        self.start as u64 + 1 - self.front - self.back
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.remaining() == 0 {
            return None;
        }
        let value = (self.start as u64 - self.front) as u32;
        self.front += 1;
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining() as usize;
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.remaining() == 0 {
            return None;
        }
        let value = self.back as u32;
        self.back += 1;
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining() as usize
    }
}

impl FusedIterator for Countdown {}
