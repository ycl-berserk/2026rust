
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
use std::collections::BTreeMap;
use task::drain_range;

fn map_from(keys: &[i32]) -> BTreeMap<i32, i32> {
    keys.iter().map(|&key| (key, key * 10)).collect()
}

#[test]
fn sub_range_only() {
    let mut map = map_from(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    let removed: Vec<(i32, i32)> = drain_range(&mut map, 3, 8).collect();
    assert_eq!(removed, vec![(3, 30), (5, 50), (7, 70)]);
    assert_eq!(
        map.keys().copied().collect::<Vec<_>>(),
        vec![0, 1, 2, 4, 6, 8, 9]
    );
}

#[test]
fn reversed_range_is_empty_and_no_panic() {
    let mut map = map_from(&[1, 2, 3, 4, 5]);
    assert_eq!(drain_range(&mut map, 5, 2).count(), 0);
    assert_eq!(map.len(), 5);

    assert_eq!(drain_range(&mut map, 3, 3).count(), 0);
    assert_eq!(map.len(), 5);
}

#[test]
fn outside_range_untouched() {
    let mut map = map_from(&[1, 2, 3, 4, 5]);
    let removed: Vec<i32> = drain_range(&mut map, 2, 4).map(|(key, _)| key).collect();
    assert_eq!(removed, vec![3]);
    assert_eq!(map.keys().copied().collect::<Vec<_>>(), vec![1, 2, 4, 5]);
}

#[test]
fn drop_early_keeps_unvisited() {
    let mut map = map_from(&[1, 2, 3, 4, 5, 6, 7]);
    {
        let mut iter = drain_range(&mut map, 1, 7);
        assert_eq!(iter.next(), Some((1, 10)));
    }
    assert!(!map.contains_key(&1));
    assert!(map.contains_key(&3));
    assert!(map.contains_key(&5));
    assert!(map.contains_key(&7));
    assert_eq!(map.len(), 6);
}

#[test]
fn negative_keys() {
    let mut map = map_from(&[-5, -4, -3, -2, -1, 0]);
    let removed: Vec<i32> = drain_range(&mut map, -4, 0).map(|(key, _)| key).collect();
    assert_eq!(removed, vec![-3, -1]);
    assert_eq!(map.keys().copied().collect::<Vec<_>>(), vec![-5, -4, -2, 0]);
}

#[test]
fn missing_range() {
    let mut map = map_from(&[10, 12, 14]);
    assert_eq!(drain_range(&mut map, 0, 5).count(), 0);
    assert_eq!(map.len(), 3);
}

}
