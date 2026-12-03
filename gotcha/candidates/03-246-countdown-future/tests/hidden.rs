use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use task::Countdown;

struct Counter(AtomicUsize);

impl Wake for Counter {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn wakes_once_per_pending() {
    let counter = Arc::new(Counter(AtomicUsize::new(0)));
    let waker = Waker::from(Arc::clone(&counter));
    let mut cx = Context::from_waker(&waker);
    let mut future = Box::pin(Countdown::new(3));

    assert!(matches!(future.as_mut().poll(&mut cx), Poll::Pending));
    assert!(matches!(future.as_mut().poll(&mut cx), Poll::Pending));
    assert!(matches!(future.as_mut().poll(&mut cx), Poll::Pending));
    assert_eq!(counter.0.load(Ordering::SeqCst), 3);

    assert_eq!(future.as_mut().poll(&mut cx), Poll::Ready(0));
    assert_eq!(counter.0.load(Ordering::SeqCst), 3);

    assert_eq!(future.as_mut().poll(&mut cx), Poll::Ready(0));
    assert_eq!(counter.0.load(Ordering::SeqCst), 3);
}

#[test]
fn zero_is_ready_immediately() {
    let counter = Arc::new(Counter(AtomicUsize::new(0)));
    let waker = Waker::from(Arc::clone(&counter));
    let mut cx = Context::from_waker(&waker);
    let mut future = Box::pin(Countdown::new(0));

    assert_eq!(future.as_mut().poll(&mut cx), Poll::Ready(0));
    assert_eq!(counter.0.load(Ordering::SeqCst), 0);
}
