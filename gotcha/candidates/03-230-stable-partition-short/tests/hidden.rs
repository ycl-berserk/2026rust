use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use task::stable_partition;

struct Counting;

static ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::SeqCst);
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
    }
}

#[global_allocator]
static A: Counting = Counting;

#[test]
fn stable_order() {
    let mut values = [1, 2, 3, 4, 5, 6];
    stable_partition(&mut values, |x| x % 2 == 0);
    assert_eq!(values, [2, 4, 6, 1, 3, 5]);
}

#[test]
fn all_true_and_all_false() {
    let mut values = [3, 1, 2];
    stable_partition(&mut values, |_| true);
    assert_eq!(values, [3, 1, 2]);

    stable_partition(&mut values, |_| false);
    assert_eq!(values, [3, 1, 2]);
}

#[test]
fn empty_and_single() {
    let mut empty: [i32; 0] = [];
    stable_partition(&mut empty, |_| true);
    assert_eq!(empty, []);

    let mut one = [7];
    stable_partition(&mut one, |_| false);
    assert_eq!(one, [7]);
}

#[test]
fn negative_and_duplicates() {
    let mut values = [2, -1, 2, -3, 0, -5, 4];
    stable_partition(&mut values, |x| x >= 0);
    assert_eq!(values, [2, 2, 0, 4, -1, -3, -5]);
}

#[test]
fn no_heap_allocation() {
    let mut values = [9, 8, 7, 6, 5, 4, 3, 2, 1];
    let before = ALLOCS.load(Ordering::SeqCst);
    stable_partition(&mut values, |x| x % 2 == 0);
    let after = ALLOCS.load(Ordering::SeqCst);
    assert_eq!(before, after);
}
