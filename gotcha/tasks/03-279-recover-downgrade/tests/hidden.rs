use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::RwLock;
use task::recover_and_downgrade;

struct State(u32);

#[test]
fn recovers_from_poison_and_downgrades() {
    let lock = RwLock::new(State(1));

    let _ = catch_unwind(AssertUnwindSafe(|| {
        let _guard = lock.write().unwrap();
        panic!("boom");
    }));
    assert!(lock.is_poisoned());

    let rg = recover_and_downgrade(&lock, |s| s.0 += 10);
    assert_eq!(rg.0, 11);
    assert!(lock.try_write().is_err());
    drop(rg);

    let guard = lock.write().unwrap_or_else(|p| p.into_inner());
    assert_eq!(guard.0, 11);
}

#[test]
fn healthy_lock_also_works() {
    let lock = RwLock::new(State(5));
    let rg = recover_and_downgrade(&lock, |s| s.0 *= 2);
    assert_eq!(rg.0, 10);
    assert!(lock.try_write().is_err());
    drop(rg);
    assert_eq!(lock.read().unwrap().0, 10);
}
