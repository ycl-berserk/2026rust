pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    let acquired = file.try_lock()?;
    if acquired {
        file.unlock()?;
    }
    Ok(acquired)
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    let acquired = file.try_lock_shared()?;
    if acquired {
        file.unlock()?;
    }
    Ok(acquired)
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    let acquired = file.try_lock()?;
    if !acquired {
        return Ok((true, 0));
    }
    file.unlock()?;
    Ok((false, file.metadata()?.len()))
}

#[derive(Clone, Debug)]
pub struct Countdown {
    start: u32,
    total: u64,
    front: u64,
    back: u64,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            start,
            total: start as u64 + 1,
            front: 0,
            back: 0,
        }
    }

    fn remaining(&self) -> u64 {
        self.total - self.front - self.back
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.remaining() == 0 {
            return None;
        }
        let value = self.start as u64 - self.front;
        self.front += 1;
        Some(value as u32)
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
        let value = self.back;
        self.back += 1;
        Some(value as u32)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining() as usize
    }
}

impl std::iter::FusedIterator for Countdown {}
