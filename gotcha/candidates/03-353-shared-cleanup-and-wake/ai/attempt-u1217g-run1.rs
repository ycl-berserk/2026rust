use std::fs::File;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Wake, Waker};

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if !a.try_lock_shared()? {
        return Ok(false);
    }

    if !b.try_lock_shared()? {
        a.unlock()?;
        return Ok(false);
    }

    b.unlock()?;
    a.unlock()?;
    Ok(true)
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

pub fn make_waker(counter: Arc<WakeCounter>) -> Waker {
    Waker::from(counter)
}
