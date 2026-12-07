use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Wake, Waker};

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
    fn default() -> Self {
        Self::new()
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

pub fn make_waker(counter: Arc<WakeCounter>) -> Waker {
    Waker::from(counter)
}
