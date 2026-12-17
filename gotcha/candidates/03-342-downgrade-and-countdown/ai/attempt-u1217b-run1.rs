use std::iter::FusedIterator;
use std::sync::{PoisonError, RwLock, RwLockReadGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard = lock.write().unwrap_or_else(PoisonError::into_inner);
    update(&mut *guard);
    drop(guard);
    lock.read().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Countdown {
    low: u32,
    high: u32,
    remaining: u64,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            low: 0,
            high: start,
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
        self.remaining -= 1;
        let value = self.high;
        self.high = self.high.saturating_sub(1);
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining as usize;
        (n, Some(n))
    }

    fn nth(&mut self, n: usize) -> Option<u32> {
        if (n as u64) >= self.remaining {
            self.remaining = 0;
            return None;
        }
        self.high -= n as u32;
        self.remaining -= n as u64;
        self.next()
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            return None;
        }
        self.remaining -= 1;
        let value = self.low;
        self.low = self.low.saturating_add(1);
        Some(value)
    }

    fn nth_back(&mut self, n: usize) -> Option<u32> {
        if (n as u64) >= self.remaining {
            self.remaining = 0;
            return None;
        }
        self.low += n as u32;
        self.remaining -= n as u64;
        self.next_back()
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining as usize
    }
}

impl FusedIterator for Countdown {}
