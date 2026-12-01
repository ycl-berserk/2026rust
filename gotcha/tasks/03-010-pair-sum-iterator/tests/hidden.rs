use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use task::pair_sums;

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

#[test]
fn empty_and_single_have_no_items() {
    assert_eq!(pair_sums(&[]).count(), 0);
    assert_eq!(pair_sums(&[42]).count(), 0);
    assert_eq!(pair_sums(&[]).len(), 0);
    assert_eq!(pair_sums(&[42]).len(), 0);
}

#[test]
fn pairs_in_order() {
    assert_eq!(pair_sums(&[1, 2]).collect::<Vec<_>>(), vec![3]);
    assert_eq!(pair_sums(&[1, 2, 3, 4]).collect::<Vec<_>>(), vec![3, 7]);
    assert_eq!(
        pair_sums(&[1, 2, 3, 4, 5, 6]).collect::<Vec<_>>(),
        vec![3, 7, 11]
    );
}

#[test]
fn odd_tail_is_ignored() {
    assert_eq!(pair_sums(&[1, 2, 3]).collect::<Vec<_>>(), vec![3]);
    assert_eq!(pair_sums(&[1, 2, 3, 4, 5]).collect::<Vec<_>>(), vec![3, 7]);
    assert_eq!(pair_sums(&[1, 2, 3, 4, 5, 6, 7]).collect::<Vec<_>>(), vec![3, 7, 11]);
}

#[test]
fn uses_i64_so_extremes_do_not_overflow() {
    assert_eq!(
        pair_sums(&[i32::MAX, i32::MAX]).collect::<Vec<_>>(),
        vec![(i32::MAX as i64) * 2]
    );
    assert_eq!(
        pair_sums(&[i32::MIN, i32::MIN]).collect::<Vec<_>>(),
        vec![(i32::MIN as i64) * 2]
    );
    assert_eq!(pair_sums(&[i32::MAX, 0]).collect::<Vec<_>>(), vec![i32::MAX as i64]);
}

#[test]
fn size_hint_and_len_stay_exact() {
    let mut iter = pair_sums(&[1, 2, 3, 4, 5]);
    assert_eq!(iter.size_hint(), (2, Some(2)));
    assert_eq!(iter.len(), 2);

    assert_eq!(iter.next(), Some(3));
    assert_eq!(iter.size_hint(), (1, Some(1)));
    assert_eq!(iter.len(), 1);

    assert_eq!(iter.next(), Some(7));
    assert_eq!(iter.size_hint(), (0, Some(0)));
    assert_eq!(iter.len(), 0);

    assert_eq!(iter.next(), None);
    assert_eq!(iter.size_hint(), (0, Some(0)));
    assert_eq!(iter.len(), 0);
}

#[test]
fn does_not_allocate_while_iterating() {
    let values: Vec<i32> = (0..2_000).collect();

    let before = ALLOCS.load(SeqCst);
    let mut iter = pair_sums(black_box(&values));
    let mut produced = 0usize;
    while let Some(sum) = iter.next() {
        black_box(sum);
        produced += 1;
    }
    let after = ALLOCS.load(SeqCst);

    assert_eq!(produced, 1_000);
    assert_eq!(after - before, 0, "迭代过程发生了堆分配");
}
