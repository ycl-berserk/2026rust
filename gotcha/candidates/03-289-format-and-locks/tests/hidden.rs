use core::fmt::NumBuffer;
use std::alloc::{GlobalAlloc, Layout, System};
use std::fs::OpenOptions;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::{busy_len, exclusive_flag, format_i64};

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

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-format-lock-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::write(&path, b"hello").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn format_is_zero_alloc_and_exact() {
    let mut buf = NumBuffer::new();
    for (n, expected) in [
        (0i64, "0"),
        (-42, "-42"),
        (i64::MAX, "9223372036854775807"),
        (i64::MIN, "-9223372036854775808"),
    ] {
        let before = ALLOCS.load(Ordering::SeqCst);
        let s = format_i64(n, &mut buf);
        let used = ALLOCS.load(Ordering::SeqCst) - before;
        assert_eq!(used, 0);
        assert_eq!(s, expected);
    }
}

#[test]
fn lock_states() {
    let path = temp_path();
    let a = open(&path);
    let b = open(&path);

    assert_eq!(exclusive_flag(&a).unwrap(), true);
    assert_eq!(busy_len(&a).unwrap(), (false, 5));

    a.try_lock().unwrap();
    assert_eq!(exclusive_flag(&b).unwrap(), false);
    assert_eq!(busy_len(&b).unwrap(), (true, 0));
    a.unlock().unwrap();

    assert_eq!(exclusive_flag(&b).unwrap(), true);
    assert_eq!(busy_len(&b).unwrap(), (false, 5));

    let _ = std::fs::remove_file(path);
}
