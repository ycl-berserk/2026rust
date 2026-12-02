//! `const` 可调用的 no-op [`Waker`]。
//!
//! [`noop_waker`] 可以在常量上下文中调用，返回的 [`Waker`] 在被
//! `wake` / `wake_by_ref` 唤醒时什么都不做，也不会 panic，
//! 并且可以安全地 `clone`。

use std::task::Waker;

/// 返回一个静态的 no-op [`Waker`]。
///
/// * 可在常量上下文（`const` / `static`）中调用：
///   `const W: &Waker = noop_waker();`
/// * [`Waker::wake`] / [`Waker::wake_by_ref`] 都是空操作，不会 panic。
/// * [`Waker::clone`] 得到的克隆同样安全可用。
///
/// 该函数没有使用 `unsafe`，完全基于标准库提供的
/// [`Waker::noop`]（稳定于 Rust 1.85，`const fn`）。
#[inline]
pub const fn noop_waker() -> &'static Waker {
    Waker::noop()
}

/// 在常量上下文中直接使用的示例常量。
pub const NOOP_WAKER: &'static Waker = noop_waker();

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Poll};

    #[test]
    fn callable_in_const_context() {
        const W: &'static Waker = noop_waker();
        let w = W.clone();
        w.wake();
        W.wake_by_ref();
    }

    #[test]
    fn wake_is_noop_and_never_panics() {
        let w = noop_waker().clone();
        w.wake_by_ref();
        w.wake_by_ref();
        w.wake();
    }

    #[test]
    fn clones_behave_the_same() {
        let a = noop_waker();
        let b = a.clone();
        let c = b.clone();
        a.wake_by_ref();
        b.wake_by_ref();
        c.wake();
    }

    #[test]
    fn usable_as_context_waker() {
        let mut fut = std::future::ready(7u8);
        let mut cx = Context::from_waker(noop_waker());
        assert_eq!(Pin::new(&mut fut).poll(&mut cx), Poll::Ready(7));
    }

    #[test]
    fn drives_async_block_to_completion() {
        let mut fut = Box::pin(async { 1 + 1 });
        let mut cx = Context::from_waker(NOOP_WAKER);
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => assert_eq!(v, 2),
            Poll::Pending => panic!("ready future should complete immediately"),
        }
    }
}
