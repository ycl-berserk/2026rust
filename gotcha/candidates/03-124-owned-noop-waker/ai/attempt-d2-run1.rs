//! 拥有所有权的 no-op [`Waker`]。
//!
//! 实现说明：构造 `Waker` 的唯一安全（不使用 `unsafe`）途径是标准库提供的
//! [`Waker::noop`]（自 Rust 1.85 起稳定），它返回 `&'static Waker`。
//! 对其调用 [`Clone::clone`] 即可得到一个**拥有所有权**的 `Waker`，
//! 该 `Waker` 的 `wake` / `wake_by_ref` 均为空操作，克隆出的每个实例
//! 仍然完全可用。

use std::task::Waker;

/// 返回一个拥有所有权的 no-op [`Waker`]。
///
/// * 返回值是拥有的 `Waker`，而非 `&Waker`，可随意移动、存放或 `'static` 捕获。
/// * 调用 [`Waker::wake`] / [`Waker::wake_by_ref`] 是空操作，不会 panic，也不会
///   唤醒任何东西。
/// * [`Clone::clone`] 产生的克隆同样是 no-op 的、完全可用的 `Waker`，
///   并且 `a.will_wake(&b)` 对任意两个本函数返回的实例都为 `true`。
///
/// # 示例
///
/// ```
/// use std::future::Future;
/// use std::pin::pin;
/// use std::task::{Context, Poll};
///
/// // 某个 no-op waker
/// let waker = noop_waker::noop_waker();
/// let cloned = waker.clone();      // 拥有所有权的克隆
/// cloned.wake();                   // 空操作
/// waker.wake_by_ref();             // 空操作
///
/// // 可以安全地放进 Context 中轮询 future
/// struct Ready;
/// impl Future for Ready {
///     type Output = ();
///     fn poll(self: std::pin::Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
///         Poll::Ready(())
///     }
/// }
///
/// let mut fut = pin!(Ready);
/// let mut cx = Context::from_waker(&waker);
/// assert!(fut.as_mut().poll(&mut cx).is_ready());
/// ```
#[must_use = "一个被丢弃的 Waker 不会做任何事；请保存它以便在需要时唤醒任务"]
pub fn noop_waker() -> Waker {
    // `Waker::noop()` 返回 `&'static Waker`；克隆它得到拥有所有权的 `Waker`。
    // 这里显式写成 `<Waker as Clone>::clone`，以避免引用自身 `Clone` 的歧义。
    <Waker as Clone>::clone(Waker::noop())
}

#[cfg(test)]
mod tests {
    use super::noop_waker;
    use std::future::Future;
    use std::pin::{Pin, pin};
    use std::task::{Context, Poll, Waker};

    #[test]
    fn is_owned_and_clonable() {
        let waker: Waker = noop_waker();
        let cloned: Waker = waker.clone();
        let moved: Waker = waker; // 拥有所有权，可移动
        drop(moved);
        drop(cloned);
    }

    #[test]
    fn wake_is_noop_and_does_not_panic() {
        let waker = noop_waker();
        waker.clone().wake(); // 按值唤醒（消费克隆）
        waker.wake_by_ref(); // 按引用唤醒
        let clones: Vec<Waker> = (0..4).map(|_| waker.clone()).collect();
        for c in clones {
            c.wake();
        }
    }

    #[test]
    fn clones_are_wake_compatible() {
        let a = noop_waker();
        let b = noop_waker().clone();
        assert!(a.will_wake(&b));
        assert!(b.will_wake(&a));
    }

    #[test]
    fn works_as_context_waker() {
        struct Ready;
        impl Future for Ready {
            type Output = ();
            fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
                Poll::Ready(())
            }
        }

        let waker = noop_waker();
        let mut cx = Context::from_waker(&waker);
        let mut fut = pin!(Ready);
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(()));
    }
}
