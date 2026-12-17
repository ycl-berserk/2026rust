use std::fmt;
use std::sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a RwLock<T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // Recover the guard even when the lock is poisoned.
    let mut guard: RwLockWriteGuard<'a, T> = match lock.write() {
        Ok(g) => g,
        Err(poisoned) => PoisonError::into_inner(poisoned),
    };

    update(&mut *guard);

    // Atomic write -> read downgrade, called as an associated function.
    RwLockWriteGuard::downgrade(guard)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Flags(pub u8);

impl fmt::Display for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Forward the whole formatter: fill, align, sign, `#`, width and zero pad.
        fmt::Display::fmt(&self.0, f)
    }
}

impl fmt::Binary for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Binary::fmt(&self.0, f)
    }
}

impl fmt::Octal for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Octal::fmt(&self.0, f)
    }
}

impl fmt::LowerHex for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerHex::fmt(&self.0, f)
    }
}

impl fmt::UpperHex for Flags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::UpperHex::fmt(&self.0, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::sync::RwLock;

    #[test]
    fn formats_respect_width_and_zero_pad() {
        assert_eq!(format!("{:08b}", Flags(10)), "00001010");
        assert_eq!(format!("{}", Flags(10)), "10");
        assert_eq!(format!("{:04}", Flags(5)), "0005");
        assert_eq!(format!("{:06}", Flags(7)), "000007");
        assert_eq!(format!("{:>6}", Flags(7)), "     7");
        assert_eq!(format!("{:08o}", Flags(8)), "00000010");
        assert_eq!(format!("{:08x}", Flags(10)), "0000000a");
        assert_eq!(format!("{:08X}", Flags(10)), "0000000A");
        assert_eq!(format!("{:#b}", Flags(10)), "0b1010");
        assert_eq!(format!("{:#o}", Flags(8)), "0o10");
        assert_eq!(format!("{:#010x}", Flags(10)), "0x0000000a");
    }

    #[test]
    fn recovers_poisoned_lock_and_downgrades() {
        let lock = RwLock::new(1u32);

        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let _g = lock.write().unwrap();
            panic!("poison the lock");
        }));
        std::panic::set_hook(prev);
        assert!(lock.is_poisoned());

        let read = recover_and_downgrade(&lock, |v| *v += 41);
        assert_eq!(*read, 42);

        // Downgraded read guard coexists with further read guards.
        let read2 = lock.read().unwrap_or_else(PoisonError::into_inner);
        assert_eq!(*read2, 42);
    }

    struct NoTraits(i32); // no Clone, no Default, no Debug

    #[test]
    fn works_without_extra_trait_bounds() {
        let lock = RwLock::new(NoTraits(3));
        let guard = recover_and_downgrade(&lock, |v| v.0 *= 2);
        assert_eq!(guard.0, 6);
    }
}
