use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use task::Registry;

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn registry_is_send_and_sync() {
    assert_send_sync::<Registry>();
}

#[test]
fn priority_then_subscription_order() {
    let registry = Registry::new();
    let log = Arc::new(Mutex::new(Vec::new()));

    for (priority, label) in [(1, "a"), (5, "b"), (1, "c"), (5, "d"), (3, "e")] {
        let log = Arc::clone(&log);
        registry.subscribe(priority, move |_| {
            log.lock().unwrap().push(label);
        });
    }

    registry.emit(0);
    assert_eq!(*log.lock().unwrap(), vec!["b", "d", "e", "a", "c"]);
}

#[test]
fn subscribing_inside_callback_waits_for_next_emit() {
    let registry = Arc::new(Registry::new());
    let inner_calls = Arc::new(AtomicUsize::new(0));
    let subscribed = Arc::new(AtomicBool::new(false));

    {
        let registry_for_callback = Arc::clone(&registry);
        let inner_calls = Arc::clone(&inner_calls);
        let subscribed = Arc::clone(&subscribed);
        registry.subscribe(0, move |_| {
            if !subscribed.swap(true, Ordering::SeqCst) {
                let inner_calls = Arc::clone(&inner_calls);
                registry_for_callback.subscribe(0, move |_| {
                    inner_calls.fetch_add(1, Ordering::SeqCst);
                });
            }
        });
    }

    registry.emit(1);
    assert_eq!(inner_calls.load(Ordering::SeqCst), 0);

    registry.emit(2);
    assert_eq!(inner_calls.load(Ordering::SeqCst), 1);
}

#[test]
fn unsubscribing_inside_callback_still_finishes_current_emit() {
    let registry = Arc::new(Registry::new());
    let b_calls = Arc::new(AtomicUsize::new(0));

    let b_id = {
        let b_calls = Arc::clone(&b_calls);
        registry.subscribe(0, move |_| {
            b_calls.fetch_add(1, Ordering::SeqCst);
        })
    };

    {
        let registry_for_callback = Arc::clone(&registry);
        registry.subscribe(0, move |_| registry_for_callback.unsubscribe(b_id));
    }

    registry.emit(1);
    assert_eq!(b_calls.load(Ordering::SeqCst), 1);

    registry.emit(2);
    assert_eq!(b_calls.load(Ordering::SeqCst), 1);
}

#[test]
fn callback_can_unsubscribe_itself() {
    let registry = Arc::new(Registry::new());
    let calls = Arc::new(AtomicUsize::new(0));
    let id_slot = Arc::new(Mutex::new(None));

    {
        let registry_for_callback = Arc::clone(&registry);
        let calls = Arc::clone(&calls);
        let id_slot_for_callback = Arc::clone(&id_slot);
        let id = registry.subscribe(0, move |_| {
            calls.fetch_add(1, Ordering::SeqCst);
            if let Some(id) = *id_slot_for_callback.lock().unwrap() {
                registry_for_callback.unsubscribe(id);
            }
        });
        *id_slot.lock().unwrap() = Some(id);
    }

    registry.emit(1);
    registry.emit(2);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn recursive_emit_does_not_deadlock() {
    let registry = Arc::new(Registry::new());
    let log = Arc::new(Mutex::new(Vec::new()));
    let recursed = Arc::new(AtomicBool::new(false));

    {
        let registry_for_callback = Arc::clone(&registry);
        let log_for_callback = Arc::clone(&log);
        let recursed = Arc::clone(&recursed);
        registry.subscribe(0, move |value| {
            if !recursed.swap(true, Ordering::SeqCst) {
                registry_for_callback.emit(value + 1);
            }
            log_for_callback.lock().unwrap().push(value);
        });
    }

    {
        let log_for_callback = Arc::clone(&log);
        registry.subscribe(0, move |value| {
            log_for_callback.lock().unwrap().push(value);
        });
    }

    registry.emit(1);
    assert_eq!(*log.lock().unwrap(), vec![2, 2, 1, 1]);
}

#[test]
fn concurrent_emits_call_every_snapshot() {
    let registry = Arc::new(Registry::new());
    let calls = Arc::new(AtomicUsize::new(0));

    for _ in 0..3 {
        let calls = Arc::clone(&calls);
        registry.subscribe(0, move |_| {
            calls.fetch_add(1, Ordering::SeqCst);
        });
    }

    let mut handles = Vec::new();
    for _ in 0..4 {
        let registry = Arc::clone(&registry);
        handles.push(std::thread::spawn(move || registry.emit(7)));
    }
    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(calls.load(Ordering::SeqCst), 12);
}

#[test]
fn unknown_unsubscribe_is_noop() {
    let registry = Registry::new();
    registry.unsubscribe(999);
    registry.unsubscribe(0);
    registry.emit(1);
}

#[test]
fn negative_priorities_are_ordered() {
    let registry = Registry::new();
    let log = Arc::new(Mutex::new(Vec::new()));

    for (priority, label) in [(-5, "neg5"), (0, "zero"), (-1, "neg1"), (5, "pos5")] {
        let log = Arc::clone(&log);
        registry.subscribe(priority, move |_| {
            log.lock().unwrap().push(label);
        });
    }

    registry.emit(0);
    assert_eq!(*log.lock().unwrap(), vec!["pos5", "zero", "neg1", "neg5"]);
}
