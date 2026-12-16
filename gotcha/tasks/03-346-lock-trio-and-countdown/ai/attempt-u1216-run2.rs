pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock() {
        Ok(true) => {
            file.unlock()?;
            Ok(true)
        }
        Ok(false) => Ok(false),
        Err(err) => Err(err),
    }
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock_shared() {
        Ok(true) => {
            file.unlock()?;
            Ok(true)
        }
        Ok(false) => Ok(false),
        Err(err) => Err(err),
    }
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    if !file.try_lock()? {
        return Ok((true, 0));
    }
    let len = file.metadata().map(|meta| meta.len());
    let unlocked = file.unlock();
    let len = len?;
    unlocked?;
    Ok((false, len))
}

#[derive(Debug, Clone, Copy)]
pub struct Countdown {
    front: u32,
    back: u32,
    remaining: u64,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            front: start,
            back: 0,
            remaining: u64::from(start) + 1,
        }
    }

    fn remaining_len(&self) -> usize {
        self.remaining as usize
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
        if self.remaining > 0 {
            self.front = self.front.wrapping_sub(1);
        }
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining_len();
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.remaining == 0 {
            return None;
        }
        let value = self.back;
        self.remaining -= 1;
        if self.remaining > 0 {
            self.back = self.back.wrapping_add(1);
        }
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining_len()
    }
}

impl std::iter::FusedIterator for Countdown {}
