//! # 拥有所有权的 no-op `Waker`
//!
//! 提供 [`noop_waker`]:一个**拥有所有权**的 [`std::task::Waker`],
//! 在被唤醒(`wake` / `wake_by_ref`)时什么都不做,且不会 panic。
//!
//! ## 实现说明
//!
//! `Waker` 的安全构造途径只有两条:
//!
//! 1. `Waker::from(Arc<W>)`,`W: Wake`(需要堆分配一个 `Arc`);
//! 2. `Waker::noop()`(Rust 1.85 起稳定):返回指向**静态** no-op waker 的
//!    `&'static Waker`,其 `vtable` 中的 `clone` 返回同一个静态实例,
//!    `wake` / `wake_by_ref` 均为空操作。
//!
//! 本实现采用第 2 条路径并对它 `clone()`,从而得到一个 `Waker` **值**
//! (拥有所有权),而不是 `&Waker`。
//!
//! * **零分配**:克隆静态 waker 不分配堆内存;
//! * **无 `unsafe`**:全部通过稳定的安全 API 完成;
//! * **可重复克隆**:每个克隆体都指向同一份静态数据,`wake` 后仍可用;
//! * **无外部依赖**:仅使用标准库。

use std::task::Waker;

/// 返回一个**拥有所有权**的、什么都不做的 [`Waker`]。
///
/// 该 waker 满足以下性质:
///
/// * `wake()` 与 `wake_by_ref()` 均为空操作,不会 panic,也不会产生副作用;
/// * `clone()` 得到的副本同样可用,克隆任意多次均可;
/// * 不进行堆分配,克隆代价为常数级(直接复用静态 `RawWakerVTable`);
/// * 可直接传入 `Context::from_waker`,用于轮询不需要真实唤醒语义的
///   `Future`(例如一次性轮询、测试、阻塞式驱动的辅助轮询等)。
///
/// # Examples
///
/// ```
/// use std::future::Future;
/// use std::pin::pin;
/// use std::task::{Context, Poll};
///
/// use noop_waker_lib::noop_waker; // (示例名称,以实际 crate 名为准)
///
/// struct Ready;
/// impl Future for Ready {
///     type Output = ();
///     fn poll(
///         self: std::pin::Pin<&mut Self>,
///         _cx: &mut Context<'_>,
///     ) -> Poll<()> {
///         Poll::Ready(())
///     }
/// }
///
/// let waker = noop_waker();
/// let cloned = waker.clone();      // 克隆后仍然可用
/// let mut cx = Context::from_waker(&waker);
/// let mut fut = pin!(Ready);
/// assert!(fut.as_mut().poll(&mut cx).is_ready());
///
/// // 唤醒是空操作,不会 panic
/// cloned.wake_by_ref();
/// cloned.wake();
/// ```
#[inline]
pub fn noop_waker() -> Waker {
    // `Waker::noop()` 给出一个 `&'static Waker`,其底层 vtable 的
    // `clone` / `wake` / `wake_by_ref` / `drop` 全部是 no-op。
    // 对其 `clone()` 便得到一个独立的、拥有所有权的 `Waker` 值。
    Waker::noop().clone()
}

#[cfg(test)]
mod tests {
    use super::noop_waker;

    use std::future::Future;
    use std::pin::{pin, Pin};
    use std::task::{Context, Poll, Waker};

    /// 唤醒必须是 no-op,且不 panic。
    #[test]
    fn wake_is_silent() {
        let waker = noop_waker();
        waker.wake_by_ref();
        let owned = waker.clone();
        owned.wake(); // 消耗所有权,不应 panic
    }

    /// 克隆之后仍然可用,且可反复克隆。
    #[test]
    fn clones_are_usable_and_interchangeable() {
        let original = noop_waker();
        let mut current = original.clone();

        for _ in 0..64 {
            let next = current.clone();
            current.wake_by_ref();
            current.wake();
            current = next;
        }
        current.wake_by_ref();
    }

    /// 返回值确实是拥有所有权的 `Waker`,而非引用。
    #[test]
    fn returns_owned_waker() {
        fn takes_ownership(w: Waker) -> Waker {
            w
        }
        let w = takes_ownership(noop_waker());
        w.wake_by_ref();
    }

    struct Ready;
    impl Future for Ready {
        type Output = ();
        fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<()> {
            Poll::Ready(())
        }
    }

    /// 可用于驱动 future 的一次轮询。
    #[test]
    fn usable_as_context_waker() {
        let waker = noop_waker();
        let mut cx = Context::from_waker(&waker);
        let mut fut = pin!(Ready);
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(()));
    }

    /// 多个 waker 指向同一 no-op 行为:彼此的 `wake` 都不产生任何状态变化。
    #[test]
    fn wake_does_not_mutate_shared_state() {
        let a = noop_waker();
        let b = a.clone();
        a.wake_by_ref();
        b.wake_by_ref();
        a.clone().wake();
        b.wake();
    }
}
