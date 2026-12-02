//! An owned, no-op [`Waker`].
//!
//! The returned waker is a fully owned `std::task::Waker` (built on an
//! `Arc`) whose `wake`/`wake_by_ref` calls do absolutely nothing.
//! Cloning it is cheap and safe; every clone behaves identically.

use std::sync::Arc;
use std::task::{Wake, Waker};

/// Internal `Wake` implementor: waking it is a no-op.
///
/// `Noop` is a zero-sized type, so it is automatically `Send + Sync + 'static`,
/// which is exactly what `Waker::from` requires.
#[derive(Debug)]
struct Noop;

impl Wake for Noop {
    fn wake(self: Arc<Self>) {
        // The `Arc` is dropped here and nothing else happens.
    }

    fn wake_by_ref(self: &Arc<Self>) {
        // Deliberately empty: this is a no-op waker.
    }
}

/// Returns an **owned** [`Waker`] that performs no action when woken.
///
/// # Examples
///
/// ```
/// use std::future::Future;
/// use std::pin::pin;
/// use std::task::{Context, Poll};
///
/// let waker = noop_waker::noop_waker();
/// let mut cx = Context::from_waker(&waker);
///
/// let mut fut = pin!(async { 42 });
/// assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(42));
///
/// // Waking is harmless.
/// let clone = waker.clone();
/// waker.wake_by_ref();
/// clone.wake();
/// ```
pub fn noop_waker() -> Waker {
    Waker::from(Arc::new(Noop))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll};

    #[test]
    fn returns_owned_waker() {
        let waker: Waker = noop_waker();
        // Deliberately not a reference; moving is fine.
        drop(waker);
    }

    #[test]
    fn wake_is_a_no_op() {
        let waker = noop_waker();
        waker.wake_by_ref(); // no panic
        let clone = waker.clone();
        clone.wake(); // no panic, consumes the clone
        waker.wake(); // no panic, consumes the original
    }

    #[test]
    fn clones_are_usable_and_equivalent() {
        let waker = noop_waker();
        let clone = waker.clone();
        assert!(waker.will_wake(&clone));
        assert!(clone.will_wake(&waker));
        clone.wake_by_ref();
    }

    #[test]
    fn works_as_a_future_context() {
        let waker = noop_waker();
        let mut cx = Context::from_waker(&waker);
        let mut fut = pin!(async { 7 });
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(7));
    }
}
