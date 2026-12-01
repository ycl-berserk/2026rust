use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use task::join_words;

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
fn joins_words_with_a_single_space() {
    assert_eq!(join_words(&["a", "b", "c"]), "a b c");
    assert_eq!(join_words(&["alpha"]), "alpha");
    assert_eq!(join_words(&["", "", ""]), "  ");
    assert_eq!(join_words(&["one", "", "three"]), "one  three");
}

#[test]
fn empty_input_is_an_empty_string() {
    assert_eq!(join_words(&[]), "");
}

#[test]
fn non_empty_input_allocates_exactly_once() {
    let cases: Vec<Vec<&str>> = vec![
        vec!["a"],
        vec!["a", "bb"],
        vec!["alpha", "beta", "gamma"],
        vec![""; 100],
        vec!["a long word", "x", "", "tail"],
    ];

    for words in cases {
        let before = ALLOCS.load(SeqCst);
        let joined = black_box(join_words(black_box(&words)));
        let after = ALLOCS.load(SeqCst);
        let allocations = after - before;
        assert_eq!(
            allocations, 1,
            "输入 {:?} 时发生了 {} 次堆分配，要求恰好 1 次",
            words, allocations
        );
        // 顺便确认结果没算错
        assert_eq!(joined, words.join(" "));
    }
}

#[test]
fn does_not_panic_on_large_input() {
    let words: Vec<&str> = (0..10_000).map(|_| "w").collect();
    let joined = join_words(&words);
    assert_eq!(joined.len(), 10_000 * 2 - 1);
}
