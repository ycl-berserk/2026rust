use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;
use std::sync::Mutex;
use task::increment;

#[test]
fn increments() {
    let counter = Mutex::new(0);
    assert_eq!(increment(&counter), 1);
    assert_eq!(increment(&counter), 2);
}

#[test]
fn recovers_after_panic() {
    let counter = Mutex::new(0);
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let _guard = counter.lock().unwrap();
        panic!("poison");
    }));
    assert_eq!(increment(&counter), 1);
    assert_eq!(increment(&counter), 2);
}

#[test]
fn concurrent_increments() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        handles.push(std::thread::spawn(move || {
            for _ in 0..100 {
                increment(&counter);
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    assert_eq!(*counter.lock().unwrap(), 400);
}
