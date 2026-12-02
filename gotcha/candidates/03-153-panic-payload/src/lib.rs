//! 1.91 的 `PanicHookInfo::payload_as_str`。

use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Mutex};

pub fn panic_message<F>(f: F) -> Option<String>
where
    F: FnOnce() + panic::UnwindSafe,
{
    let slot = Arc::new(Mutex::new(None::<String>));
    let slot_hook = Arc::clone(&slot);
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if let Some(text) = info.payload_as_str() {
            *slot_hook.lock().unwrap() = Some(text.to_string());
        }
    }));

    let result = panic::catch_unwind(AssertUnwindSafe(f));
    panic::set_hook(previous);

    if result.is_ok() {
        None
    } else {
        slot.lock().unwrap().clone()
    }
}
