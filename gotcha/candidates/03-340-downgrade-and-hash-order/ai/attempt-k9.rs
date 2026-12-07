use std::hash::{Hash, Hasher};
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 中毒时不 panic：用 PoisonError 里携带的 guard 恢复。
    let mut guard: RwLockWriteGuard<'a, T> = match lock.write() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    update(&mut *guard);

    // 写锁 -> 读锁，原子降级（关联函数，不是 guard.downgrade()）。
    RwLockWriteGuard::downgrade(guard)
}

pub struct Pair {
    pub first: i32,
    pub second: i32,
}

impl Pair {
    pub fn new(first: i32, second: i32) -> Self {
        Self { first, second }
    }
}

impl Hash for Pair {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.second);
        state.write_i32(self.first);
    }
}

impl Clone for Pair {
    fn clone(&self) -> Self {
        *self
    }
}

impl Copy for Pair {}

impl Default for Pair {
    fn default() -> Self {
        Self { first: 0, second: 0 }
    }
}

impl PartialEq for Pair {
    fn eq(&self, other: &Self) -> bool {
        self.first == other.first && self.second == other.second
    }
}

impl Eq for Pair {}

impl std::fmt::Debug for Pair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pair")
            .field("first", &self.first)
            .field("second", &self.second)
            .finish()
    }
}
