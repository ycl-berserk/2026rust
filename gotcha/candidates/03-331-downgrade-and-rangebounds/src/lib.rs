use std::ops::{Bound, RangeBounds};
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

pub fn recover_and_downgrade<'a, T, F>(lock: &'a RwLock<T>, update: F) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard = match lock.write() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    update(&mut *guard);
    RwLockWriteGuard::downgrade(guard)
}

pub struct Span {
    pub start: i32,
    pub end: i32,
}

impl RangeBounds<i32> for Span {
    fn start_bound(&self) -> Bound<&i32> {
        Bound::Included(&self.start)
    }

    fn end_bound(&self) -> Bound<&i32> {
        Bound::Excluded(&self.end)
    }
}
