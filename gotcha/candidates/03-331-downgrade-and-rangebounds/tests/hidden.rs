use std::ops::{Bound, RangeBounds};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::RwLock;
use task::{recover_and_downgrade, Span};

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
    assert_eq!(lock.write().unwrap_or_else(|p| p.into_inner()).0, 11);
}

#[test]
fn span_range_bounds() {
    let span = Span { start: 1, end: 4 };
    assert!(span.contains(&1));
    assert!(span.contains(&3));
    assert!(!span.contains(&4));
    assert!(!span.contains(&0));
    match span.start_bound() {
        Bound::Included(value) => assert_eq!(*value, 1),
        other => panic!("unexpected: {other:?}"),
    }
    match span.end_bound() {
        Bound::Excluded(value) => assert_eq!(*value, 4),
        other => panic!("unexpected: {other:?}"),
    }
}
