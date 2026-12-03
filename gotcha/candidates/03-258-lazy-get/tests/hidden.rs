use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;
use task::{init_mut, peek};

#[test]
fn peek_does_not_initialize() {
    let calls = AtomicUsize::new(0);
    let cell = LazyLock::new(|| {
        calls.fetch_add(1, Ordering::SeqCst);
        String::from("hello")
    });

    assert!(peek(&cell).is_none());
    assert!(peek(&cell).is_none());
    assert_eq!(calls.load(Ordering::SeqCst), 0);

    assert_eq!(&*cell, "hello");
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    assert_eq!(peek(&cell).map(String::as_str), Some("hello"));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn init_mut_initializes_once() {
    let calls = AtomicUsize::new(0);
    let mut cell = LazyLock::new(|| {
        calls.fetch_add(1, Ordering::SeqCst);
        41u32
    });

    *init_mut(&mut cell) += 1;
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    *init_mut(&mut cell) += 1;
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(*cell, 43);
}
