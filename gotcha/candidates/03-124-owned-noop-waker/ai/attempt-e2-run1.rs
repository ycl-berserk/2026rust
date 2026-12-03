//! 拥有所有权的 no-op [`Waker`]。
//!
//! 实现方式：借助标准库的 [`Wake`] trait + `Arc`，通过安全的
//! `Waker::from(Arc<W>)` 转换构造出一个**拥有所有权**的 `Waker`，
//! 全程不使用 `unsafe`，不依赖任何外部 crate。

use std::sync::Arc;
use std::task::{Wake, Waker};

/// 空操作的 `Wake` 实现。
///
/// 它以 `Arc<Self>` 的形式被 `Waker` 内部引用计数地持有，
/// 因此 `Waker` 自身是拥有所有权、可 `clone()`、可安全释放的。
#[derive(Debug, Default, Clone, Copy)]
struct NoopWake;

impl Wake for NoopWake {
    /// 唤醒（消耗所有权）：什么都不做。
    fn wake(self: Arc<Self>) {
        // 有意留空：no-op。
        //
        // 这里没有手动 drop `Arc` 的必要，`self` 会在函数结束时
        // 自动递减引用计数并（在必要时）释放。
    }

    /// 以引用方式唤醒：什么都不做。
    fn wake_by_ref(self: &Arc<Self>) {
        // 有意留空：no-op。
    }
}

/// 返回一个**拥有所有权**的 [`Waker`]，其 `wake()` / `wake_by_ref()` 均为空操作。
///
/// 返回的 `Waker` 满足：
///
/// 1. 是拥有所有权的 `Waker`（而非 `&Waker`），可被 `std::task::Context` 直接使用；
/// 2. 被唤醒时不产生任何副作用，也不会 panic；
/// 3. `clone()` 后仍然可用，所有副本共享同一个 no-op 行为；
/// 4. 不含 `unsafe`，仅使用标准库。
///
/// # 示例
///
/// ```
/// use std::task::{Context, Waker};
/// use std::pin::pin;
///
/// let waker = noop_waker::noop_waker();
/// let mut cx = Context::from_waker(&waker);
/// // 任何轮询都不会因为唤醒而触发实际唤醒逻辑。
/// let _ = &mut cx;
/// ```
pub fn noop_waker() -> Waker {
    // `Waker::from(Arc<W>)` 要求 `W: Wake + Send + Sync + 'static`，
    // `NoopWake` 是零大小类型，天然满足这些约束。
    Waker::from(Arc::new(NoopWake))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::task::Context;

    #[test]
    fn wake_is_noop_and_does_not_panic() {
        let w = noop_waker();
        w.clone().wake(); // 消耗所有权
        w.wake_by_ref(); // 按引用
    }

    #[test]
    fn clone_remains_usable() {
        let w1 = noop_waker();
        let w2 = w1.clone();

        w1.clone().wake();
        w2.clone().wake();
        w1.wake_by_ref();
        w2.wake_by_ref();

        // 两个副本行为一致
        assert_eq!(w1.will_wake(&w2), true);
    }

    #[test]
    fn works_with_context() {
        let w = noop_waker();
        let mut cx = Context::from_waker(&w);
        cx.waker().wake_by_ref();
        cx.waker().clone().wake();
    }

    #[test]
    fn is_owned_not_borrowed() {
        // 编译期即证明返回值是拥有所有权的 `Waker`：
        // 若返回 `&Waker`，下面的 `move` 出函数作用域会无法编译。
        let owned: Waker = noop_waker();
        drop(owned);
    }
}
