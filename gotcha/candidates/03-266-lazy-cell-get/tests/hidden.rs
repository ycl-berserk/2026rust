use std::cell::{Cell, LazyCell};
use task::{init_mut, peek};

#[test]
fn peek_does_not_initialize() {
    let calls = Cell::new(0);
    let cell = LazyCell::new(|| {
        calls.set(calls.get() + 1);
        String::from("hello")
    });

    assert!(peek(&cell).is_none());
    assert!(peek(&cell).is_none());
    assert_eq!(calls.get(), 0);

    assert_eq!(&*cell, "hello");
    assert_eq!(calls.get(), 1);

    assert_eq!(peek(&cell).map(String::as_str), Some("hello"));
    assert_eq!(calls.get(), 1);
}

#[test]
fn init_mut_initializes_once() {
    let calls = Cell::new(0);
    let mut cell = LazyCell::new(|| {
        calls.set(calls.get() + 1);
        41u32
    });

    *init_mut(&mut cell) += 1;
    assert_eq!(calls.get(), 1);

    *init_mut(&mut cell) += 1;
    assert_eq!(calls.get(), 1);
    assert_eq!(*cell, 43);
}
