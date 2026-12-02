use std::alloc::{GlobalAlloc, Layout, System};
use std::cmp::Ordering;
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use task::{stable_partition, stable_sort};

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

#[derive(Debug)]
struct Tagged {
    key: i32,
    tag: usize,
}

impl PartialEq for Tagged {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for Tagged {}

impl PartialOrd for Tagged {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Tagged {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key.cmp(&other.key)
    }
}

fn expected_partition(values: &[i32], keep: impl Fn(i32) -> bool) -> Vec<i32> {
    let mut result: Vec<i32> = values.iter().copied().filter(|value| keep(*value)).collect();
    result.extend(values.iter().copied().filter(|value| !keep(*value)));
    result
}

#[test]
fn partition_is_stable() {
    let mut values = [1, 2, 3, 4, 5, 6];
    stable_partition(&mut values, |value| value % 2 == 0);
    assert_eq!(values, [2, 4, 6, 1, 3, 5]);

    let mut duplicates = [5, -2, 5, -4, 0, -2, 7];
    stable_partition(&mut duplicates, |value| value < 0);
    assert_eq!(duplicates, [-2, -4, -2, 5, 5, 0, 7]);
}

#[test]
fn partition_edge_cases() {
    let mut empty: [i32; 0] = [];
    stable_partition(&mut empty, |_| true);

    let mut all_true = [3, 1, 2];
    stable_partition(&mut all_true, |_| true);
    assert_eq!(all_true, [3, 1, 2]);

    let mut all_false = [3, 1, 2];
    stable_partition(&mut all_false, |_| false);
    assert_eq!(all_false, [3, 1, 2]);
}

#[test]
fn partition_does_not_allocate() {
    let mut values: Vec<i32> = (0..300).map(|index| (index * 37) % 101 - 50).collect();
    let copy = values.clone();
    let before = ALLOCS.load(SeqCst);

    stable_partition(black_box(&mut values), |value| value % 3 == 0);

    let after = ALLOCS.load(SeqCst);
    assert_eq!(after - before, 0, "stable_partition 不允许堆分配");
    assert_eq!(values, expected_partition(&copy, |value| value % 3 == 0));
}

#[test]
fn sort_is_ascending_and_stable() {
    let mut values = vec![
        Tagged { key: 2, tag: 0 },
        Tagged { key: 1, tag: 1 },
        Tagged { key: 2, tag: 2 },
        Tagged { key: 1, tag: 3 },
        Tagged { key: 2, tag: 4 },
        Tagged { key: 1, tag: 5 },
    ];

    stable_sort(&mut values);

    let actual: Vec<(i32, usize)> = values.iter().map(|item| (item.key, item.tag)).collect();
    assert_eq!(
        actual,
        vec![(1, 1), (1, 3), (1, 5), (2, 0), (2, 2), (2, 4)]
    );
}

#[test]
fn sort_edge_cases() {
    let mut empty: [i32; 0] = [];
    stable_sort(&mut empty);

    let mut single = [7];
    stable_sort(&mut single);
    assert_eq!(single, [7]);

    let mut sorted = [1, 2, 3, 4];
    stable_sort(&mut sorted);
    assert_eq!(sorted, [1, 2, 3, 4]);

    let mut reversed = [4, 3, 2, 1];
    stable_sort(&mut reversed);
    assert_eq!(reversed, [1, 2, 3, 4]);
}

#[test]
fn sort_does_not_allocate() {
    let mut values: Vec<Tagged> = (0..400)
        .map(|index| Tagged {
            key: ((index * 37) % 23) as i32,
            tag: index,
        })
        .collect();
    let before = ALLOCS.load(SeqCst);

    stable_sort(black_box(&mut values));

    let after = ALLOCS.load(SeqCst);
    assert_eq!(after - before, 0, "stable_sort 不允许堆分配");
    assert!(values.windows(2).all(|pair| pair[0].key <= pair[1].key));
}

#[test]
fn large_sort_keeps_stability() {
    let mut values: Vec<Tagged> = (0..1_000)
        .map(|index| Tagged {
            key: (index % 10) as i32,
            tag: index,
        })
        .collect();

    stable_sort(&mut values);

    for window in values.chunks(100) {
        let key = window[0].key;
        assert!(window.iter().all(|item| item.key == key));
        assert!(window.windows(2).all(|pair| pair[0].tag < pair[1].tag));
    }
}
