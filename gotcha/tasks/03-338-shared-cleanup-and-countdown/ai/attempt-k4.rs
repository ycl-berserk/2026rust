use std::fs::File;
use std::io;
use std::iter::FusedIterator;

fn try_shared(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(acquired) => Ok(acquired),
        Err(err) if err.kind() == io::ErrorKind::WouldBlock => Ok(false),
        Err(err) => Err(err),
    }
}

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if !try_shared(a)? {
        return Ok(false);
    }

    let acquired_b = match try_shared(b) {
        Ok(acquired) => acquired,
        Err(err) => {
            let _ = a.unlock();
            return Err(err);
        }
    };

    if !acquired_b {
        a.unlock()?;
        return Ok(false);
    }

    let first = a.unlock();
    let second = b.unlock();
    first?;
    second?;
    Ok(true)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Countdown {
    start: u32,
    from_front: u64,
    from_back: u64,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            start,
            from_front: 0,
            from_back: 0,
        }
    }

    fn total(&self) -> u64 {
        self.start as u64 + 1
    }

    fn remaining(&self) -> usize {
        (self.total() - self.from_front - self.from_back) as usize
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.remaining() == 0 {
            return None;
        }
        let value = self.start as u64 - self.from_front;
        self.from_front += 1;
        Some(value as u32)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining();
        (n, Some(n))
    }

    fn count(self) -> usize {
        self.remaining()
    }

    fn last(mut self) -> Option<u32> {
        self.next_back()
    }

    fn nth(&mut self, n: usize) -> Option<u32> {
        let n = n as u64;
        if n >= self.remaining() as u64 {
            self.from_front = self.total() - self.from_back;
            None
        } else {
            self.from_front += n;
            self.next()
        }
    }

    fn advance_by(&mut self, n: usize) -> Result<(), usize> {
        let skipped = self.remaining().min(n);
        self.from_front += skipped as u64;
        if skipped == n {
            Ok(())
        } else {
            Err(n - skipped)
        }
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.remaining() == 0 {
            return None;
        }
        let value = self.from_back;
        self.from_back += 1;
        Some(value as u32)
    }

    fn advance_back_by(&mut self, n: usize) -> Result<(), usize> {
        let skipped = self.remaining().min(n);
        self.from_back += skipped as u64;
        if skipped == n {
            Ok(())
        } else {
            Err(n - skipped)
        }
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining()
    }
}

impl FusedIterator for Countdown {}
