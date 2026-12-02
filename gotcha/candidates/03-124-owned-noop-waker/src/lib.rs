//! `Waker::noop()` 返回 `&'static Waker`，题目要 owned，所以要 clone。

use std::task::Waker;

pub fn noop_waker() -> Waker {
    Waker::noop().clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_and_noop() {
        let waker = noop_waker();
        waker.wake_by_ref();
        let cloned = waker.clone();
        cloned.wake();
    }
}
