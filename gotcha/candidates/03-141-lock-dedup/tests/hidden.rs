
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
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use task::dedup_stable;

struct Counting;

static ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, SeqCst);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, SeqCst);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, SeqCst);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

struct NoTraits(i32);

impl PartialEq for NoTraits {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

#[test]
fn removes_duplicates_preserving_first_occurrence() {
    let mut values = vec![3, 1, 3, 2, 1, 4, 2, 5];
    dedup_stable(&mut values);
    assert_eq!(values, vec![3, 1, 2, 4, 5]);
}

#[test]
fn edge_cases() {
    let mut empty: Vec<i32> = Vec::new();
    dedup_stable(&mut empty);
    assert_eq!(empty, Vec::<i32>::new());

    let mut single = vec![7];
    dedup_stable(&mut single);
    assert_eq!(single, vec![7]);

    let mut all_same = vec![4, 4, 4, 4, 4];
    dedup_stable(&mut all_same);
    assert_eq!(all_same, vec![4]);

    let mut no_duplicates = vec![1, 2, 3, 4];
    dedup_stable(&mut no_duplicates);
    assert_eq!(no_duplicates, vec![1, 2, 3, 4]);
}

#[test]
fn works_without_clone_hash_or_ord() {
    let mut values = vec![
        NoTraits(3),
        NoTraits(1),
        NoTraits(3),
        NoTraits(2),
        NoTraits(1),
    ];
    dedup_stable(&mut values);
    let actual: Vec<i32> = values.iter().map(|value| value.0).collect();
    assert_eq!(actual, vec![3, 1, 2]);
}

#[test]
fn does_not_allocate_and_keeps_capacity() {
    let mut values: Vec<i32> = (0..200).map(|index| (index * 17) % 50).collect();
    let capacity = values.capacity();
    let before = ALLOCS.load(SeqCst);

    dedup_stable(black_box(&mut values));

    let after = ALLOCS.load(SeqCst);
    assert_eq!(after - before, 0, "dedup_stable 不允许堆分配");
    assert_eq!(values.capacity(), capacity, "capacity 不应改变");
}

#[test]
fn large_input_is_correct() {
    let mut values: Vec<i32> = (0..1_000).map(|index| index % 100).collect();
    dedup_stable(&mut values);
    let expected: Vec<i32> = (0..100).collect();
    assert_eq!(values, expected);
}

}
