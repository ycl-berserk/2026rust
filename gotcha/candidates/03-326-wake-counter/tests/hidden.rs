use std::sync::atomic::Ordering;
use std::sync::Arc;
use task::{make_waker, WakeCounter};

#[test]
fn wake_by_ref_counts() {
    let counter = Arc::new(WakeCounter::new());
    let waker = make_waker(counter.clone());
    waker.wake_by_ref();
    assert_eq!(counter.count.load(Ordering::SeqCst), 1);
    let clone = waker.clone();
    clone.wake_by_ref();
    assert_eq!(counter.count.load(Ordering::SeqCst), 2);
}

#[test]
fn wake_consumes_and_counts() {
    let counter = Arc::new(WakeCounter::new());
    let waker = make_waker(counter.clone());
    waker.wake();
    assert_eq!(counter.count.load(Ordering::SeqCst), 1);
}
