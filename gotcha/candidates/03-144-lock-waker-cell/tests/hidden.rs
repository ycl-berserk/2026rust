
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
use std::task::Waker;
use task::noop_waker;

fn assert_owned(_: Waker) {}

#[test]
fn returns_owned_waker() {
    let waker: Waker = noop_waker();
    assert_owned(waker);
}

#[test]
fn wake_is_noop() {
    let waker = noop_waker();
    waker.wake_by_ref();
    waker.wake_by_ref();
}

#[test]
fn clone_is_usable() {
    let waker = noop_waker();
    let cloned = waker.clone();
    cloned.wake();
    waker.wake_by_ref();
}

#[test]
fn can_move_into_thread() {
    let waker = noop_waker();
    let handle = std::thread::spawn(move || {
        waker.wake_by_ref();
        waker.wake();
    });
    handle.join().unwrap();
}

}

mod part3_tests {
use std::cell::Cell;
use task::{cells, get_all, set_at};

#[test]
fn slots_share_the_underlying_array() {
    let cell = Cell::new([10u8, 20, 30, 40]);
    let slots = cells(&cell);

    slots[0].set(1);
    slots[3].set(4);
    assert_eq!(cell.get(), [1, 20, 30, 4]);

    cell.set([7, 8, 9, 10]);
    assert_eq!(slots[0].get(), 7);
    assert_eq!(slots[3].get(), 10);
}

#[test]
fn set_at_writes_in_bounds_and_rejects_out_of_bounds() {
    let cell = Cell::new([0u8; 4]);

    assert!(set_at(&cell, 0, 11));
    assert!(set_at(&cell, 3, 44));
    assert!(!set_at(&cell, 4, 99));
    assert!(!set_at(&cell, usize::MAX, 99));

    assert_eq!(get_all(&cell), [11, 0, 0, 44]);
}

#[test]
fn zero_length_array() {
    let cell = Cell::new([0u8; 0]);
    let slots = cells(&cell);
    assert_eq!(slots.len(), 0);
    assert!(!set_at(&cell, 0, 1));
    assert_eq!(get_all(&cell), [0u8; 0]);
}

#[test]
fn single_element() {
    let cell = Cell::new([5u8]);
    assert_eq!(cells(&cell)[0].get(), 5);
    assert!(set_at(&cell, 0, 9));
    assert_eq!(get_all(&cell), [9]);
}

#[test]
fn larger_array() {
    let mut initial = [0u8; 32];
    for (index, slot) in initial.iter_mut().enumerate() {
        *slot = index as u8;
    }
    let cell = Cell::new(initial);

    let slots = cells(&cell);
    for (index, slot) in slots.iter().enumerate() {
        assert_eq!(slot.get(), index as u8);
    }

    for index in 0..32 {
        assert!(set_at(&cell, index, 255 - index as u8));
    }
    let values = get_all(&cell);
    for index in 0..32 {
        assert_eq!(values[index], 255 - index as u8);
    }
}

}
