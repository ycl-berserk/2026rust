pub fn lock_both_shared(
    a: &std::fs::File,
    b: &std::fs::File,
) -> std::io::Result<bool> {
    if !a.try_lock_shared()? {
        return Ok(false);
    }

    match b.try_lock_shared() {
        Ok(true) => {
            b.unlock()?;
            a.unlock()?;
            Ok(true)
        }
        Ok(false) => {
            a.unlock()?;
            Ok(false)
        }
        Err(e) => {
            let _ = a.unlock();
            Err(e)
        }
    }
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

    fn total(&self) -> u64 {
        u64::from(self.start) + 1
    }

    fn taken(&self) -> u64 {
        self.front + self.back
    }

    fn remaining(&self) -> u64 {
        self.total() - self.taken()
    }

    fn len_usize(&self) -> usize {
        self.remaining() as usize
    }

    fn exhaust(&mut self) {
        self.front = self.total();
        self.back = 0;
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.remaining() == 0 {
            return None;
        }
        let value = (u64::from(self.start) - self.front) as u32;
        self.front += 1;
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.len_usize();
        (len, Some(len))
    }

    fn nth(&mut self, n: usize) -> Option<u32> {
        let skip = n as u64;
        if skip >= self.remaining() {
            self.exhaust();
            return None;
        }
        self.front += skip;
        self.next()
    }

    fn last(mut self) -> Option<u32> {
        if self.remaining() == 0 {
            return None;
        }
        let value = self.back as u32;
        self.exhaust();
        Some(value)
    }

    fn count(mut self) -> usize {
        let n = self.len_usize();
        self.exhaust();
        n
    }
}

impl std::iter::DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.remaining() == 0 {
            return None;
        }
        let value = self.back as u32;
        self.back += 1;
        Some(value)
    }

    fn nth_back(&mut self, n: usize) -> Option<u32> {
        let skip = n as u64;
        if skip >= self.remaining() {
            self.exhaust();
            return None;
        }
        self.back += skip;
        self.next_back()
    }
}

impl std::iter::ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.len_usize()
    }
}

impl std::iter::FusedIterator for Countdown {}
