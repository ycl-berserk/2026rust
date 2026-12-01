use std::alloc::{GlobalAlloc, Layout, System};
use std::borrow::Cow;
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use task::collapse_spaces;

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
fn already_normalized_is_borrowed_without_allocation() {
    for input in ["", "a", "a b", "hello world 123", "x-y_z"] {
        let before = ALLOCS.load(SeqCst);
        let result = black_box(collapse_spaces(black_box(input)));
        let after = ALLOCS.load(SeqCst);

        match &result {
            Cow::Borrowed(borrowed) => assert_eq!(*borrowed, input),
            Cow::Owned(owned) => panic!("{input:?} 没有变化，却返回了 Owned({owned:?})"),
        }
        assert_eq!(after - before, 0, "输入 {input:?} 返回 Borrowed 时不应分配");
    }
}

#[test]
fn changed_input_is_owned_with_collapsed_content() {
    let cases = [
        ("a  b", "a b"),
        ("  a b  ", "a b"),
        ("\t a \n b \t", "a b"),
        ("a\u{3000}b", "a b"),
        ("   ", ""),
        ("\t\n", ""),
        ("a\n\n\nb", "a b"),
        ("  leading", "leading"),
        ("trailing  ", "trailing"),
    ];

    for (input, expected) in cases {
        match collapse_spaces(input) {
            Cow::Owned(owned) => assert_eq!(owned, expected, "输入 {input:?}"),
            Cow::Borrowed(borrowed) => {
                panic!("{input:?} 需要折叠，却返回了 Borrowed({borrowed:?})")
            }
        }
    }
}

#[test]
fn handles_repeated_whitespace_runs() {
    assert_eq!(collapse_spaces("a     b\tc\nd"), "a b c d");
    assert_eq!(collapse_spaces(" \t\r\n a \t\r\n b \t\r\n "), "a b");
}

#[test]
fn idempotent() {
    let first = collapse_spaces("  a   b  c  ").into_owned();
    assert!(matches!(collapse_spaces(&first), Cow::Borrowed(_)));
    assert_eq!(collapse_spaces(&first), first);
}
