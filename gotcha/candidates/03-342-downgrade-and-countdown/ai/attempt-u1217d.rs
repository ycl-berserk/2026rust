use std::iter::FusedIterator;
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 用 PoisonError::into_inner 恢复中毒的写锁
    let mut write = RwLock::write(lock).unwrap_or_else(PoisonError::into_inner);
    update(&mut *write);

    // 写 -> 读 降级：释放写锁后立即用锁自身的关联函数 RwLock::read 取得读锁，
    // 期间不经过任何未受保护的数据访问，因此对 T 无需 Clone/Default/Debug
    drop(write);
    RwLock::read(lock).unwrap_or_else(PoisonError::into_inner)
}

pub struct Countdown {
    total: u64,
    taken_front: u64,
    taken_back: u64,
}

impl Countdown {
    pub fn new(start: u32) -> Countdown {
        Countdown {
            total: start as u64 + 1,
            taken_front: 0,
            taken_back: 0,
        }
    }

    fn remaining(&self) -> u64 {
        self.total - self.taken_front - self.taken_back
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.remaining() == 0 {
            return None;
        }
        let value = (self.total - 1 - self.taken_front) as u32;
        self.taken_front += 1;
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
        let value = self.taken_back as u32;
        self.taken_back += 1;
        Some(value)
    }
}

impl ExactSizeIterator for Countdown {
    fn len(&self) -> usize {
        self.remaining() as usize
    }
}

impl FusedIterator for Countdown {}
