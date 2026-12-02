
mod part1_tests {
use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{lock_shared, try_lock_exclusive, try_lock_shared, unlock};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-lock-shared-test-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn multiple_shared_locks_allowed() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let first = open(&path);
    let second = open(&path);

    assert_eq!(try_lock_shared(&first).unwrap(), true);
    assert_eq!(try_lock_shared(&second).unwrap(), true);
    unlock(&first).unwrap();
    unlock(&second).unwrap();

    drop(first);
    drop(second);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn exclusive_blocked_by_shared() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let shared = open(&path);
    let exclusive = open(&path);

    assert_eq!(try_lock_shared(&shared).unwrap(), true);
    assert_eq!(try_lock_exclusive(&exclusive).unwrap(), false);
    unlock(&shared).unwrap();
    assert_eq!(try_lock_exclusive(&exclusive).unwrap(), true);
    unlock(&exclusive).unwrap();

    drop(shared);
    drop(exclusive);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn shared_blocked_by_exclusive() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let exclusive = open(&path);
    let shared = open(&path);

    assert_eq!(try_lock_exclusive(&exclusive).unwrap(), true);
    assert_eq!(try_lock_shared(&shared).unwrap(), false);
    unlock(&exclusive).unwrap();
    assert_eq!(try_lock_shared(&shared).unwrap(), true);
    unlock(&shared).unwrap();

    drop(exclusive);
    drop(shared);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn blocking_shared_lock_works() {
    let path = temp_path();
    std::fs::write(&path, b"x").unwrap();
    let file = open(&path);
    lock_shared(&file).unwrap();
    unlock(&file).unwrap();
    drop(file);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn lock_does_not_change_contents() {
    let path = temp_path();
    std::fs::write(&path, b"hello").unwrap();
    let file = open(&path);
    lock_shared(&file).unwrap();
    unlock(&file).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"hello");
    drop(file);
    let _ = std::fs::remove_file(&path);
}

}

mod part2_tests {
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

}
