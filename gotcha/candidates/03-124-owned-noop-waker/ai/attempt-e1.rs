//! An owned, no-op [`Waker`].
//!
//! [`Waker::noop`] has been stable since Rust 1.85 and provides a `&'static Waker`
//! whose `wake` / `wake_by_ref` do absolutely nothing and never panic. Cloning that
//! reference produces a fully owned, self-contained `Waker` with the same semantics.
//!
//! This crate is `#![forbid(unsafe_code)]`-compatible: implementing a `RawWaker`
//! by hand would require `unsafe`, so we build on the standard library's no-op
//! waker instead.

use std::task::Waker;

/// Creates an **owned** [`Waker`] that does nothing when woken.
///
/// The returned `Waker`:
///
/// * is owned (it does not borrow anything and can outlive the call),
/// * performs no work on [`Waker::wake`] or [`Waker::wake_by_ref`],
/// * never panics,
/// * can be [`Waker::clone`]d, and every clone behaves identically.
///
/// # Examples
///
/// ```
/// use std::future::Future;
/// use std::pin::pin;
/// use std::task::{Context, Poll};
///
/// fn poll_once<F: Future>(fut: &mut F) -> Poll<F::Output> {
///     let waker = noop_waker::noop_waker();
///     let mut cx = Context::from_waker(&waker);
///     fut.as_mut().poll(&mut cx)
/// }
///
/// let mut fut = pin!(async { 42 });
/// assert_eq!(poll_once(&mut fut), Poll::Ready(42));
/// ```
#[inline]
pub fn noop_waker() -> Waker {
    // `Waker::noop()` -> `&'static Waker`; `.clone()` gives us the owned value.
    Waker::noop().clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;
    use std::pin::pin;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Context, Poll};

    #[test]
    fn wake_is_a_no_op_and_does_not_panic() {
        let waker = noop_waker();
        waker.wake_by_ref();
        waker.clone().wake();
        // Still usable after being woken.
        waker.wake_by_ref();
    }

    #[test]
    fn clones_behave_identically() {
        let a = noop_waker();
        let b = a.clone();
        let c = b.clone();
        for w in [a, b, c] {
            w.clone().wake();
        }
    }

    #[test]
    fn can_be_used_to_poll_a_future() {
        static POLL_COUNT: AtomicUsize = AtomicUsize::new(0);

        struct OnceThenReady;

        impl Future for OnceThenReady {
            type Output = ();
            fn poll(self: std::pin::Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
                if POLL_COUNT.fetch_add(1, Ordering::SeqCst) == 0 {
                    // A no-op waker: re-scheduling does nothing, so the future is
                    // simply polled again manually below.
                    Poll::Pending
                } else {
                    Poll::Ready(())
                }
            }
        }

        let mut fut = pin!(OnceThenReady);
        let waker = noop_waker();
        let mut cx = Context::from_waker(&waker);

        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Pending);
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(()));
    }
}
