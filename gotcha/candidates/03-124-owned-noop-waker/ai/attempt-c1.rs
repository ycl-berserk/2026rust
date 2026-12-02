//! 拥有所有权的 no-op [`Waker`] 实现。
//!
//! 思路：使用标准库中自 Rust 1.51 起稳定的 [`Wake`] trait，
//! 配合 `impl<W: Wake + Send + Sync + 'static> From<Arc<W>> for Waker`，
//! 在**完全安全**的 Rust 中构造出一个拥有所有权的 [`Waker`]。
//! 全程无 `unsafe`、无外部 crate。

use std::sync::{Arc, OnceLock};
use std::task::{Wake, Waker};

/// 空操作的 waker 状态：被唤醒时什么都不做，也不 panic。
struct NoopWaker;

impl Wake for NoopWaker {
    /// 取得所有权的唤醒（`wake()`）：空操作。
    fn wake(self: Arc<Self>) {
        // no-op：丢弃 `Arc`，不做任何调度/通知。
    }

    /// 借用式唤醒（`wake_by_ref()`）：空操作。
    ///
    /// 覆盖默认实现，避免无谓的 `Arc` 克隆。
    fn wake_by_ref(self: &Arc<Self>) {
        // no-op
    }
}

/// 返回一个**拥有所有权**的 no-op [`Waker`]。
///
/// * 被 `wake()` / `wake_by_ref()` 唤醒时为空操作，绝不会 panic；
/// * `clone()` 之后依然可用，行为完全一致；
/// * 内部共享同一个 `Arc`（通过 `OnceLock` 缓存），因此不会产生额外分配，
///   且 `waker.will_wake(&noop_waker())` 为 `true`。
pub fn noop_waker() -> Waker {
    static NOOP_WAKER: OnceLock<Waker> = OnceLock::new();
    NOOP_WAKER
        .get_or_init(|| Waker::from(Arc::new(NoopWaker)))
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::task::Context;

    #[test]
    fn wake_is_noop_and_does_not_panic() {
        let waker = noop_waker();
        let clone = waker.clone();

        // 消耗克隆体的 wake()
        clone.wake();
        // 借用式 wake_by_ref()
        waker.wake_by_ref();

        // 原 waker 在 clone 被消耗后依然可用
        let mut cx = Context::from_waker(&waker);
        cx.waker().wake_by_ref();

        assert!(waker.will_wake(&noop_waker()));
    }
}
