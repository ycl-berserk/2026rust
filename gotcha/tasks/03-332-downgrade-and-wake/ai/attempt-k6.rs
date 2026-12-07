use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock, RwLockReadGuard};
use std::task::{Wake, Waker};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    let mut guard = lock.write().unwrap_or_else(|e| e.into_inner());
    update(&mut *guard);
    drop(guard);
    lock.read().unwrap_or_else(|e| e.into_inner())
}

pub struct WakeCounter {
    pub count: AtomicUsize,
}

impl WakeCounter {
    pub fn new() -> WakeCounter {
        WakeCounter {
            count: AtomicUsize::new(0),
        }
    }
}

impl Default for WakeCounter {
    fn default() -> WakeCounter {
        WakeCounter::new()
    }
}

impl Wake for WakeCounter {
    fn wake(self: Arc<Self>) {
        self.count.fetch_add(1, Ordering::SeqCst);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.count.fetch_add(1, Ordering::SeqCst);
    }
}

pub fn make_waker(counter: std::sync::Arc<WakeCounter>) -> Waker {
    Waker::from(counter)
}
