use std::sync::Arc;
use task::Counter;

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn counter_is_send_and_sync() {
    assert_send_sync::<Counter>();
}

#[test]
fn starts_at_zero() {
    assert_eq!(Counter::new().get(), 0);
}

#[test]
fn single_threaded_increments() {
    let counter = Counter::new();
    for _ in 0..1_000 {
        counter.incr();
    }
    assert_eq!(counter.get(), 1_000);
}

#[test]
fn shared_across_threads_without_losing_counts() {
    let counter = Arc::new(Counter::new());
    let mut handles = Vec::new();
    for _ in 0..8 {
        let shared = Arc::clone(&counter);
        handles.push(std::thread::spawn(move || {
            for _ in 0..10_000 {
                shared.incr();
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    assert_eq!(counter.get(), 80_000);
}

#[test]
fn two_counters_are_independent() {
    let a = Counter::new();
    let b = Counter::new();
    a.incr();
    a.incr();
    b.incr();
    assert_eq!(a.get(), 2);
    assert_eq!(b.get(), 1);
}
