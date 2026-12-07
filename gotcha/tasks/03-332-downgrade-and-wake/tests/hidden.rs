use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::Ordering;
use std::sync::{Arc, RwLock};
use task::{make_waker, recover_and_downgrade, WakeCounter};

struct State(u32);

#[test]
fn recovers_and_downgrades() {
    let lock = RwLock::new(State(1));
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let _guard = lock.write().unwrap();
        panic!("boom");
    }));
    let rg = recover_and_downgrade(&lock, |s| s.0 += 10);
    assert_eq!(rg.0, 11);
    assert!(lock.try_write().is_err());
    drop(rg);
}

#[test]
fn wake_counts() {
    let counter = Arc::new(WakeCounter::new());
    let waker = make_waker(counter.clone());
    waker.wake_by_ref();
    let clone = waker.clone();
    clone.wake_by_ref();
    waker.wake();
    assert_eq!(counter.count.load(Ordering::SeqCst), 3);
}
