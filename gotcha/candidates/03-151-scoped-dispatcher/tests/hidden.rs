use std::panic::{catch_unwind, panic_any};
use std::rc::Rc;
use task::{current, with_dispatcher};

#[test]
fn restores_outer_value_after_unwinding() {
    assert_eq!(current(1), 1);
    with_dispatcher(2, || {
        let error = catch_unwind(|| {
            with_dispatcher(3, || {
                assert_eq!(current(1), 3);
                panic_any(7_u64);
            });
        })
        .unwrap_err();
        assert_eq!(error.downcast_ref::<u64>(), Some(&7));
        assert_eq!(current(1), 2);
    });
    assert_eq!(current(1), 1);
}

#[test]
fn restores_fallback_after_outermost_panic() {
    let result = catch_unwind(|| with_dispatcher(0, || panic!("outer scope")));
    assert!(result.is_err());
    assert_eq!(current(11), 11);
    assert_eq!(current(12), 12);
}

#[test]
fn child_thread_does_not_inherit_override() {
    with_dispatcher(2, || {
        std::thread::spawn(|| {
            assert_eq!(current(1), 1);
            with_dispatcher(3, || assert_eq!(current(1), 3));
            assert_eq!(current(1), 1);
        })
        .join()
        .unwrap();
        assert_eq!(current(1), 2);
    });
}

#[test]
fn permits_a_borrowed_non_send_return_value() {
    let value = Rc::new(7);
    let mut calls = 0;
    let borrowed = with_dispatcher(0, || {
        calls += 1;
        assert_eq!(current(8), 0);
        &value
    });
    assert_eq!(calls, 1);
    assert!(Rc::ptr_eq(borrowed, &value));
}
