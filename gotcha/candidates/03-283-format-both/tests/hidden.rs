use core::fmt::NumBuffer;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{format_signed, format_unsigned};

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
fn signed_zero_alloc_and_exact() {
    let mut buf = NumBuffer::new();
    for (n, expected) in [
        (0i128, "0"),
        (-42, "-42"),
        (i128::MAX, "170141183460469231731687303715884105727"),
        (i128::MIN, "-170141183460469231731687303715884105728"),
    ] {
        let before = ALLOCS.load(Ordering::SeqCst);
        let s = format_signed(n, &mut buf);
        let used = ALLOCS.load(Ordering::SeqCst) - before;
        assert_eq!(used, 0, "allocated {used} times for {n}");
        assert_eq!(s, expected);
    }
}

#[test]
fn unsigned_zero_alloc_and_exact() {
    let mut buf = NumBuffer::new();
    for (n, expected) in [
        (0u128, "0"),
        (42, "42"),
        (u128::MAX, "340282366920938463463374607431768211455"),
    ] {
        let before = ALLOCS.load(Ordering::SeqCst);
        let s = format_unsigned(n, &mut buf);
        let used = ALLOCS.load(Ordering::SeqCst) - before;
        assert_eq!(used, 0, "allocated {used} times for {n}");
        assert_eq!(s, expected);
    }
}
