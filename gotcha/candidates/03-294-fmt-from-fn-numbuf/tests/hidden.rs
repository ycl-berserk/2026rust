use core::fmt::NumBuffer;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{format_i128, make_display};

struct CountingAlloc;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

#[test]
fn make_display_supports_display_and_debug() {
    let w = make_display(|f| write!(f, "val={}", 42));
    assert_eq!(format!("{w}"), "val=42");
    assert_eq!(format!("{w:?}"), "val=42");
}

#[test]
fn format_i128_zero_alloc_extremes() {
    let mut buf = NumBuffer::new();
    for (n, expected) in [
        (0i128, "0"),
        (-42, "-42"),
        (i128::MAX, "170141183460469231731687303715884105727"),
        (i128::MIN, "-170141183460469231731687303715884105728"),
    ] {
        let before = ALLOCS.load(Ordering::SeqCst);
        let s = format_i128(n, &mut buf);
        let used = ALLOCS.load(Ordering::SeqCst) - before;
        assert_eq!(used, 0, "format_i128 allocated {used} times for {n}");
        assert_eq!(s, expected);
    }
}
