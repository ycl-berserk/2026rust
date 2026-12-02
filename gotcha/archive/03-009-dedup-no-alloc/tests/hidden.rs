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
