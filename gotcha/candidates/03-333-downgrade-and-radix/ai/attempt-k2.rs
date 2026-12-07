pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 拿到写锁：若锁中毒，用 PoisonError::into_inner 取回真实的守卫继续用。
    let mut guard = match lock.write() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };

    // 在持有写锁时执行更新。
    update(&mut *guard);

    // 原子降级：RwLockWriteGuard::downgrade 是关联函数，
    // 它在不释放锁的前提下把写锁转成读锁，中间没有可被其他写者插入的空隙。
    std::sync::RwLockWriteGuard::downgrade(guard)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Flags(pub u8);

impl std::fmt::Display for Flags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.0, f)
    }
}

impl std::fmt::Binary for Flags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Binary::fmt(&self.0, f)
    }
}

impl std::fmt::Octal for Flags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Octal::fmt(&self.0, f)
    }
}

impl std::fmt::LowerHex for Flags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::LowerHex::fmt(&self.0, f)
    }
}

impl std::fmt::UpperHex for Flags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::UpperHex::fmt(&self.0, f)
    }
}
