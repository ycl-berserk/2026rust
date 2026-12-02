//! 线程内临时分发器（thread-local temporary dispatcher）。
//!
//! 每个线程维护一个独立的 ID 栈：`with_dispatcher` 压入一个临时 ID，
//! `current` 返回栈顶（最内层）ID；栈为空时返回调用者提供的 `fallback`。
//! 通过 `Drop` 保证在正常返回和 panic 栈展开两种路径上都恢复到调用前的状态。

#![forbid(unsafe_code)]

use std::cell::RefCell;

thread_local! {
    /// 当前线程的临时分发器 ID 栈，栈顶即最内层的覆盖。
    static STACK: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

/// RAII 守卫：在作用域结束（包括 panic 栈展开）时弹出本次压入的 ID。
struct Guard {
    /// 压栈是否成功；若线程局部存储已销毁则无需也无法弹出。
    active: bool,
}

impl Drop for Guard {
    fn drop(&mut self) {
        if self.active {
            let _ = STACK.try_with(|stack| {
                let _ = stack.borrow_mut().pop();
            });
        }
    }
}

/// 返回当前线程最内层的临时分发器 ID；没有覆盖时返回 `fallback`。
pub fn current(fallback: u32) -> u32 {
    STACK
        .try_with(|stack| stack.borrow().last().copied().unwrap_or(fallback))
        .unwrap_or(fallback)
}

/// 在当前线程设置临时 ID `id`，调用 `run` 一次并原样返回其返回值。
///
/// `run` 可以再次调用本模块的两个函数，形成嵌套；内部调用结束后恢复外层 ID。
/// 若 `run` panic，状态在栈展开过程中恢复，同一个 panic 继续向外传播。
pub fn with_dispatcher<T>(id: u32, run: impl FnOnce() -> T) -> T {
    // 先压栈，随后立刻释放对 RefCell 的借用，确保 `run` 能自由地重入。
    let active = STACK
        .try_with(|stack| stack.borrow_mut().push(id))
        .is_ok();
    let _guard = Guard { active };
    run()
}

#[cfg(test)]
mod tests {
    use super::{current, with_dispatcher};
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::sync::mpsc::channel;
    use std::thread;

    #[test]
    fn fallback_and_nesting() {
        assert_eq!(current(9), 9);
        assert_eq!(with_dispatcher(1, || current(9)), 1);
        assert_eq!(with_dispatcher(0, || current(9)), 0);
        assert_eq!(with_dispatcher(1, || with_dispatcher(2, || current(9))), 2);
        assert_eq!(
            with_dispatcher(1, || {
                with_dispatcher(2, || current(9));
                current(9)
            }),
            1
        );
        assert_eq!(current(9), 9);
    }

    #[test]
    fn panic_restores_state() {
        let result = catch_unwind(AssertUnwindSafe(|| {
            with_dispatcher(1, || {
                with_dispatcher::<()>(2, || panic!("boom"));
            })
        }));
        assert!(result.is_err());
        assert_eq!(current(9), 9);

        assert_eq!(
            with_dispatcher(3, || {
                let _ = catch_unwind(AssertUnwindSafe(|| {
                    with_dispatcher::<()>(4, || panic!("bang"));
                }));
                current(9)
            }),
            3
        );
        assert_eq!(current(9), 9);
    }

    #[test]
    fn other_threads_are_isolated() {
        let (tx, rx) = channel();
        with_dispatcher(7, || {
            let handle = thread::spawn(move || tx.send(current(42)).unwrap());
            handle.join().unwrap();
        });
        assert_eq!(rx.recv().unwrap(), 42);
    }

    #[test]
    fn run_may_borrow_caller_data() {
        let owned = String::from("hello");
        let borrowed: &str = with_dispatcher(1, || &owned[..]);
        assert_eq!(borrowed, "hello");
    }
}
