use std::hash::{Hash, Hasher};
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

pub struct Pair {
    pub first: i32,
    pub second: i32,
}

impl Hash for Pair {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.second);
        state.write_i32(self.first);
    }
}
