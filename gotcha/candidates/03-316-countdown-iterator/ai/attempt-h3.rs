use std::iter::FusedIterator;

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
        let value = self.front;
        self.remaining -= 1;
        if self.front > self.back {
            self.front -= 1;
        }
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
            Some(self.back)
        }
    }

    fn nth(&mut self, n: usize) -> Option<u32> {
        if n >= self.remaining {
            self.remaining = 0;
            return None;
        }
        let value = self.front - (n as u32);
        self.remaining -= n + 1;
        if value > self.back {
            self.front = value - 1;
        }
        Some(value)
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            return None;
        }
        let value = self.back;
        self.remaining -= 1;
        if self.back < self.front {
            self.back += 1;
        }
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining
    }
}

impl FusedIterator for Countdown {}
