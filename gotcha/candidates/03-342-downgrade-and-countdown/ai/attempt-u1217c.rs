pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard: std::sync::RwLockWriteGuard<'a, T> =
        lock.write().unwrap_or_else(|e| e.into_inner());
    update(&mut *guard);
    std::sync::RwLockWriteGuard::downgrade(guard)
}

#[derive(Clone, Debug)]
pub struct Countdown {
    lo: u32,
    hi: u32,
    done: bool,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            lo: 0,
            hi: start,
            done: false,
        }
    }

    fn remaining(&self) -> usize {
        if self.done {
            0
        } else {
            (self.hi as u64 - self.lo as u64 + 1) as usize
        }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.done {
            return None;
        }
        let value = self.hi;
        if self.hi == self.lo {
            self.done = true;
        } else {
            self.hi -= 1;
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
        let value = self.lo;
        if self.lo == self.hi {
            self.done = true;
        } else {
            self.lo += 1;
        }
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining()
    }
}

impl std::iter::FusedIterator for Countdown {}
