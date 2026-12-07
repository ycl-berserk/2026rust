use std::ops::{Bound, RangeBounds};
use std::sync::{PoisonError, RwLock, RwLockReadGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut write_guard = lock.write().unwrap_or_else(PoisonError::into_inner);
    update(&mut *write_guard);
    drop(write_guard);
    lock.read().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Span {
    pub start: i32,
    pub end: i32,
}

impl Span {
    pub fn new(start: i32, end: i32) -> Self {
        Span { start, end }
    }
}

impl RangeBounds<i32> for Span {
    fn start_bound(&self) -> Bound<&i32> {
        Bound::Included(&self.start)
    }

    fn end_bound(&self) -> Bound<&i32> {
        Bound::Excluded(&self.end)
    }
}
