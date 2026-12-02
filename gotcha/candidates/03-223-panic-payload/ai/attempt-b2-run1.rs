//! 捕获 panic 的字符串 payload。
//!
//! `panic_message` 会运行闭包 `f`，如果 `f` panic，则尝试取出 payload 中的字符串
//! 内容；如果没有 panic，或者 payload 不是字符串类型，则返回 `None`。

use std::panic::{self, UnwindSafe};

/// 执行 `f`，捕获它产生的 panic payload 中的字符串内容。
///
/// * `f` 正常返回（没有 panic）→ `None`
/// * `f` 以 `&'static str` payload（如 `panic!("boom")`）panic → `Some("boom".to_string())`
/// * `f` 以 `String` payload（如 `panic!("{}", x)`、`panic_any(String::from(..))`）panic
///   → `Some(payload.clone())`
/// * `f` 以其它 payload（如 `panic_any(123)`）panic → `None`
///
/// 在运行 `f` 期间会临时把 panic hook 换成静默 hook（避免捕获时把消息打到 stderr），
/// 无论是否发生 panic，结束后都会恢复进入本函数时的 hook，因此不会影响后续代码/测试。
pub fn panic_message<F>(f: F) -> Option<String>
where
    F: FnOnce() + UnwindSafe,
{
    // 取出当前 hook（并让默认 hook 暂时代替它），随后安装静默 hook。
    let previous_hook = panic::take_hook();
    panic::set_hook(Box::new(|_info| {}));

    // catch_unwind 只能捕获“可 unwind”的 panic；payload 在 Err(Box<dyn Any + Send>) 中。
    let outcome = panic::catch_unwind(f);

    // 无论结果如何，都恢复进入本函数前的 panic hook。
    panic::set_hook(previous_hook);

    let payload = match outcome {
        Ok(()) => return None,
        Err(payload) => payload,
    };

    // panic!("字面量") 的 payload 是 `&'static str`；
    // panic!("{}", ..) / panic_any(String::from(..)) 的 payload 是 `String`。
    if let Some(msg) = payload.downcast_ref::<&'static str>() {
        Some((*msg).to_owned())
    } else if let Some(msg) = payload.downcast_ref::<String>() {
        Some(msg.clone())
    } else {
        // 其它类型的 payload（例如 panic_any(123)）不算字符串，返回 None。
        None
    }
}

#[cfg(test)]
mod tests {
    use super::panic_message;
    use std::panic;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, MutexGuard};

    // 这些用例会短暂替换全局 panic hook，因此彼此串行执行。
    static SERIAL: Mutex<()> = Mutex::new(());

    fn lock() -> MutexGuard<'static, ()> {
        SERIAL.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn no_panic_returns_none() {
        let _g = lock();
        assert_eq!(panic_message(|| {}), None);
    }

    #[test]
    fn static_str_payload() {
        let _g = lock();
        assert_eq!(panic_message(|| panic!("boom")), Some(String::from("boom")));
    }

    #[test]
    fn formatted_payload_is_string() {
        let _g = lock();
        assert_eq!(
            panic_message(|| panic!("code = {}", 42)),
            Some(String::from("code = 42"))
        );
    }

    #[test]
    fn string_payload_from_panic_any() {
        let _g = lock();
        assert_eq!(
            panic_message(|| panic_any(String::from("custom"))),
            Some(String::from("custom"))
        );
    }

    #[test]
    fn non_string_payload_returns_none() {
        let _g = lock();
        assert_eq!(panic_message(|| panic_any(123_i32)), None);
    }

    #[test]
    fn hook_is_restored_afterwards() {
        let _g = lock();

        let hits = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&hits);
        panic::set_hook(Box::new(move |_| {
            counted.fetch_add(1, Ordering::SeqCst);
        }));

        assert_eq!(
            panic_message(|| panic!("captured")),
            Some(String::from("captured"))
        );
        // 捕获期间使用静默 hook，自定义 hook 尚未被调用。
        assert_eq!(hits.load(Ordering::SeqCst), 0);

        // 调用结束后原来的 hook 又生效了。
        let _ = panic::catch_unwind(|| panic!("after"));
        assert_eq!(hits.load(Ordering::SeqCst), 1);

        // 还原默认 hook，避免影响本二进制中的其它测试。
        let _ = panic::take_hook();
    }
}
