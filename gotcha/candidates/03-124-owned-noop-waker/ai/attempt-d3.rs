//! 拥有所有权的 no-op Waker 实现。
//!
//! 通过 [`std::task::Wake`] + `Arc` 构造一个拥有所有权的 [`Waker`]：
//! `wake()` / `wake_by_ref()` 均为空操作，`clone()` 由 `Waker` 自身的
//! 引用计数克隆保证安全可用，全程不使用 `unsafe` 与外部 crate。

use std::sync::Arc;
use std::task::{Wake, Waker};

/// 空操作的 [`Wake`] 实现：被唤醒时什么都不做。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct NoopWake;

impl Wake for NoopWake {
    /// 消耗所有权地唤醒：空操作。
    fn wake(self: Arc<Self>) {
        // no-op
    }

    /// 借用式唤醒：空操作（不覆盖默认实现会克隆 Arc，这里显式给出以避免任何分配）。
    fn wake_by_ref(self: &Arc<Self>) {
        // no-op
    }
}

/// 返回一个**拥有所有权**的 no-op [`Waker`]。
///
/// - 它是一个独立的值（不是 `&'static Waker`）；
/// - `wake()` / `wake_by_ref()` 为空操作，绝不 panic；
/// - `clone()` 之后仍然可用，多次克隆/唤醒安全；
/// - 不使用 `unsafe`，仅依赖标准库。
pub fn noop_waker() -> Waker {
    Waker::from(Arc::new(NoopWake))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_is_noop() {
        let w = noop_waker();
        w.clone().wake(); // 消耗所有权
        w.wake_by_ref(); // 借用
    }

    #[test]
    fn clone_stays_usable() {
        let w = noop_waker();
        let w2 = w.clone();
        let w3 = w2.clone();
        w.wake_by_ref();
        w2.wake_by_ref();
        w3.wake();
    }

    #[test]
    fn works_with_futures() {
        use std::future::Future;
        use std::pin::pin;
        use std::task::{Context, Poll};

        let waker = noop_waker();
        let mut cx = Context::from_waker(&waker);
        let mut fut = pin!(std::future::ready(42u32));
        assert_eq!(fut.as_mut().poll(&mut cx), Poll::Ready(42));
    }
}
