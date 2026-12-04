use std::alloc::{GlobalAlloc, Layout, System};
use std::mem::MaybeUninit;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use task::{arc_zeroed, rc_zeroed};

struct PoisonAlloc;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for PoisonAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() && layout.size() > 0 {
            unsafe { core::ptr::write_bytes(ptr, 0xAA, layout.size()) };
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc_zeroed(layout) }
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
static GLOBAL: PoisonAlloc = PoisonAlloc;

#[test]
fn arc_slice_is_zeroed_with_one_allocation() {
    let empty: Arc<[MaybeUninit<u64>]> = arc_zeroed(0);
    assert_eq!(empty.len(), 0);

    let before = ALLOCS.load(Ordering::SeqCst);
    let arc: Arc<[MaybeUninit<u64>]> = arc_zeroed(32);
    let used = ALLOCS.load(Ordering::SeqCst) - before;
    assert_eq!(used, 1, "expected 1 allocation, got {used}");
    assert_eq!(arc.len(), 32);
    for elem in arc.iter() {
        assert_eq!(unsafe { elem.assume_init() }, 0);
    }
}

#[test]
fn rc_slice_is_zeroed_with_one_allocation() {
    let empty: Rc<[MaybeUninit<u8>]> = rc_zeroed(0);
    assert_eq!(empty.len(), 0);

    let before = ALLOCS.load(Ordering::SeqCst);
    let rc: Rc<[MaybeUninit<u8>]> = rc_zeroed(128);
    let used = ALLOCS.load(Ordering::SeqCst) - before;
    assert_eq!(used, 1, "expected 1 allocation, got {used}");
    assert_eq!(rc.len(), 128);
    for elem in rc.iter() {
        assert_eq!(unsafe { elem.assume_init() }, 0);
    }
}
