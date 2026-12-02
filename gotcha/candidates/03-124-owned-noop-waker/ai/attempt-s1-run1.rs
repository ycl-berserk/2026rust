//! 拥有所有权的 no-op [`Waker`]。
//!
//! 实现说明：
//! - [`Waker`] 无法用纯安全代码从 [`RawWaker`](std::task::RawWaker) 组装出来
//!   （[`Waker::from_raw`] 是 `unsafe`），而要求又禁止使用 `unsafe`。
//! - 标准库自 Rust 1.85 起稳定了 [`Waker::noop`]：它返回一个**拥有所有权**的
//!   `Waker`，`wake` / `wake_by_ref` 均为空操作，`clone` 语义正确且永不 panic。
//!   因此在 Rust 1.91 上直接复用它是完全合规（且零开销）的做法。
//! - 若将来需要自定义空实现，也可以用安全 API [`Waker::new`] + [`Wake`]：
//!   `Waker::new(Arc::new(NoopWake))`，其中 `NoopWake::wake` 为空体。

use std::task::Waker;

/// 返回一个拥有所有权的 no-op [`Waker`]。
///
/// # 语义保证
///
/// * 返回值是拥有的 `Waker`，可自由传递、存入结构体或 `Arc`，不必担心生命周期。
/// * 调用 [`Waker::wake`] 或 [`Waker::wake_by_ref`] 不产生任何效果，
///   既不唤醒任何东西，也不会 panic。
/// * [`Clone`] 产生的是语义相同的独立句柄，克隆体同样可用于构造 [`std::task::Context`]。
///
/// # 示例
///
/// ```
/// use std::future::Future;
/// use std::pin::pin;
/// use std::task::{Context, Poll};
///
/// let waker = noop_waker::noop_waker();
/// let mut cx = Context::from_waker(&waker);
/// let mut fut = pin!(std::future::ready(42));
/// assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(42));
/// ```
#[must_use]
#[inline]
pub fn noop_waker() -> Waker {
    // 标准库提供的拥有所有权的空 waker：vtable 中所有操作都是空实现，
    // 不持有任何分配，clone 只是复制句柄。
    Waker::noop()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::pin::pin;
    use std::task::{Context, Poll};

    #[test]
    fn wake_and_wake_by_ref_are_noops() {
        let waker = noop_waker();
        waker.wake_by_ref();
        waker.clone().wake();
        waker.wake(); // 按值唤醒：同样什么都不做
    }

    #[test]
    fn clones_are_usable_and_owned() {
        let original = noop_waker();
        let cloned = original.clone();

        // 克隆体独立存活，可被移动到别处、可再次克隆。
        let moved = cloned;
        let again = moved.clone();
        again.wake_by_ref();
        original.wake_by_ref();
    }

    #[test]
    fn works_as_context_for_polling() {
        let waker = noop_waker();
        let mut cx = Context::from_waker(&waker);

        let mut pending = pin!(std::future::pending::<i32>());
        assert_eq!(pending.as_mut().poll(&mut cx), Poll::Pending);

        let mut done = pin!(std::future::ready(7));
        assert_eq!(done.as_mut().poll(&mut cx), Poll::Ready(7));
    }

    #[test]
    fn future_can_use_it_repeatedly() {
        use std::future::Future;

        struct Once {
            done: bool,
        }

        impl Future for Once {
            type Output = ();
            fn poll(
                mut self: std::pin::Pin<&mut Self>,
                cx: &mut Context<'_>,
            ) -> Poll<()> {
                if self.done {
                    Poll::Ready(())
                } else {
                    self.done = true;
                    // 在 no-op waker 上登记唤醒请求：不会 panic，也不会有副作用。
                    cx.waker().wake_by_ref();
                    cx.waker().clone().wake();
                    Poll::Pending
                }
            }
        }

        let waker = noop_waker();
        let mut cx = Context::from_waker(&waker);
        let mut fut = pin!(Once { done: false });
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Pending);
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(()));
    }
}
