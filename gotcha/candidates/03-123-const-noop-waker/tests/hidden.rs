use std::task::Waker;
use task::noop_waker;

const W: &'static Waker = noop_waker();

#[test]
fn usable_in_const_context() {
    W.wake_by_ref();
    W.wake_by_ref();
}

#[test]
fn clone_is_usable() {
    let a = noop_waker();
    let b = a.clone();
    b.wake_by_ref();
    a.wake_by_ref();
}

#[test]
fn wake_consumes_clone_without_panic() {
    let a = noop_waker().clone();
    let b = a.clone();
    a.wake();
    b.wake_by_ref();
}

#[test]
fn two_static_wakers_are_usable() {
    noop_waker().wake_by_ref();
    noop_waker().wake_by_ref();
}

