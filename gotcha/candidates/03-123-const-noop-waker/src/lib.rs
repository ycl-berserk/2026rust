//! 1.85 起 `Waker::noop()` 可以在 const 上下文里使用。

use std::task::Waker;

pub const fn noop_waker() -> &'static Waker {
    Waker::noop()
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: &'static Waker = noop_waker();

    #[test]
    fn const_and_noop() {
        W.wake_by_ref();
        let cloned = W.clone();
        cloned.wake_by_ref();
    }
}

